# gpui-fast-macos native-demand patch

Commit `6205cbc1cdab45f3105c75c8cf1fa47fefbb9748` imports the published `gpui-fast-macos` 0.1.19 crate unchanged
from crates.io (archive checksum
`fdd942d0efb252055a70d7ee8117e28e4327a58997b41899c8fac6ce46e757e4`).
The normalized Cargo manifest and registry dependencies remain unchanged so this
single platform crate shares the consumer's existing gpui-fast 0.1.19 core.

The source delta is the macOS native-demand fix carried forward from `kiweely-macos-0.1.13-frame-pacing`
(`e80784f87231312580d011a41c6284caf18adf1c`, originally proposed in
https://github.com/longbridge/gpui-fast/pull/137):
A frame request that arrives while no Metal link is attached (inside `displayLayer:`'s synchronous draw,
which detaches the link, or before the window is first seen visible) damages the view as well, through a weak
reference, so it is never dropped: GPUI asks only when a clean window turns dirty, and a dropped request left a
window unpainted with every later update ignored (https://github.com/hesong12/kiweely/issues/5712).
A request that a running Metal link will deliver at the next vsync damages nothing: damaging the view for every
request had AppKit draw each scroll and animation frame through `displayLayer:`, which detaches the link, presents
synchronously with the transaction and builds a new link, so frames left the display's pacing and scrolling
stuttered. 0.1.19 pauses the link of a hidden window instead of dropping it; that pause counts as a paused link here. Only a paused link, no link, or a request during `displayLayer:` that leaves no link attached damages it.

The window answers the application's focused-element question with its content view's answer (AccessKit's own `add_focus_forwarder_to_window_class`, once for the shared `GPUIWindow` class): without it macOS named the window, not the focused field, to VoiceOver and password managers (https://github.com/hesong12/kiweely/issues/6684).

A window GPUI has dropped no longer keeps its frame callback while its native window waits to be closed: that callback asked for a frame no link could deliver and damaged the view again on every `displayLayer:`, which kept the main thread in the draw loop, so a quit that had closed the window never ended the app (https://github.com/hesong12/kiweely/issues/6932).

A frame request left to a running link damages the view if no frame has come 100 ms later. The display of a virtual machine can stop its vsync for many seconds while its link still counts as running; the window then kept showing what it had last drawn (14 of 400 updates lost in three such stretches, none on a physical display).

No other platform, renderer, layout or core behavior is changed.

Consumer failure and real-app evidence:
https://github.com/hesong12/kiweely/issues/5152

## render_to_image outside test-support

`render_to_image` (and, on this platform, the code it calls) is compiled without the `test-support` feature, so an
application can draw a window that is never shown into an image. Every other `test-support` item is unchanged.
