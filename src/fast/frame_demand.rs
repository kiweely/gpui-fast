//! Native damage for a frame requested while the compositor is idle.

use std::{rc::Rc, time::Duration};

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::rc::Weak;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSView;

use crate::display_link::MetalFrames;

/// A running link delivers every 8 to 16 ms. A frame still missing after this long is not coming from it.
const LATE: Duration = Duration::from_millis(100);

/// Damages the view when the link has not delivered a requested frame in time. A virtual machine's display can stop
/// its vsync for many seconds while its link still counts as running, and the window then kept its last frame. One
/// check is due at a time; it is asked for again while requests keep coming, and not at all once the window is idle.
fn watch(frames: &Rc<MetalFrames>, view: &Weak<NSView>) {
    if frames.watched.replace(true) {
        return;
    }
    let due = Box::new(Due {
        frames: Rc::downgrade(frames),
        view: view.clone(),
        served: frames.served(),
    });
    let when = DispatchTime::NOW.time(LATE.as_nanos() as i64);
    // SAFETY: `check` takes back the box exactly once, on the main queue, the only thread these windows live on.
    unsafe { DispatchQueue::exec_after_f(when, DispatchQueue::main(), Box::into_raw(due).cast(), check) };
}

struct Due {
    frames: std::rc::Weak<MetalFrames>,
    view: Weak<NSView>,
    served: u64,
}

extern "C" fn check(due: *mut std::ffi::c_void) {
    // SAFETY: `watch` made this box and hands it over once.
    let due = unsafe { Box::from_raw(due.cast::<Due>()) };
    let Some(frames) = due.frames.upgrade() else {
        return;
    };
    frames.watched.set(false);
    if !frames.is_waiting() {
        return;
    }
    if frames.served() != due.served {
        // Served, and asked again since: that request is owed its own check.
        watch(&frames, &due.view);
    } else if let Some(view) = due.view.load() {
        view.setNeedsDisplay(true);
    }
}

pub(crate) struct FrameDemand {
    waker: Option<Rc<dyn Fn()>>,
}

impl FrameDemand {
    /// `native_view` may be null (no view to damage).
    pub(crate) unsafe fn new(
        frames: Option<&Rc<MetalFrames>>,
        native_view: *mut AnyObject,
    ) -> Self {
        // Weak, so a waker GPUI keeps after the window closes never reaches a freed view.
        // SAFETY: the caller passes a live view or null.
        let view = unsafe { native_view.cast::<NSView>().as_ref() }.map(Weak::from);
        let waker = frames.map(|frames| {
            let frames = Rc::downgrade(frames);
            Rc::new(move || {
                // GPUI asks for a frame only when a clean window turns dirty, so a request must
                // never be dropped. Unpausing alone can leave an idle compositor without native
                // damage, and a request that arrives before the window was first seen visible has
                // no link to unpause at all: either way the window stayed unpainted with every
                // later update ignored. Damaging the view makes AppKit call `displayLayer:`, which
                // draws and attaches a link again. A running link needs no damage (`MetalFrames::wake`).
                let Some(frames) = frames.upgrade() else {
                    return;
                };
                let damage = frames.wake();
                let Some(view) = view.as_ref() else {
                    return;
                };
                if !damage {
                    watch(&frames, view);
                } else if let Some(view) = view.load() {
                    view.setNeedsDisplay(true);
                }
            }) as Rc<dyn Fn()>
        });
        Self { waker }
    }

    pub(crate) fn schedule_frame(&self) {
        if let Some(waker) = &self.waker {
            waker();
        }
    }

    pub(crate) fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        self.waker.clone()
    }
}

#[cfg(test)]
mod tests {
    use std::{ptr, rc::Rc};

    use crate::display_link::MetalFrames;

    use super::FrameDemand;

    #[test]
    fn borrowed_source_does_not_reenter_or_touch_the_view() {
        let frames = Rc::new(MetalFrames::default());
        // No view is given, so there is nothing to damage.
        let demand = unsafe { FrameDemand::new(Some(&frames), ptr::null_mut()) };
        let replacing = frames.source.borrow_mut();
        demand.frame_waker().unwrap()();
        assert!(replacing.is_none());
    }
}
