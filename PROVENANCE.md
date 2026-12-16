# gpui-fast-windows snap-layout patch

Commit `3b8fa62f5aefc5198253551cbf2c02648b42441b` imports the published `gpui-fast-windows` 0.1.19 crate unchanged
from crates.io (archive checksum
`8051f3079f399692b4cddbcd413f08610a0bd30732e051ce5f9d0de331e3a9a5`). The normalized manifest and registry
dependencies are unchanged, so this single platform crate shares the consumer's gpui-fast 0.1.19 core.

The second commit is the only source delta: a window with `appears_transparent` (the app draws its own title bar)
is created with `WS_CAPTION`. The existing `WM_NCCALCSIZE` handling already keeps the client area over the caption,
so nothing extra is drawn; with the style, Windows 11 opens its snap layouts when the pointer hovers a button the
app marks `WindowControlArea::Max` (verified on Windows 11 build 26200: snap flyout shows with it, does not without).

(Note: the earlier non-topmost DirectComposition `CreateTargetForHwnd(hwnd, false)` patch from 0.1.13 is already
upstream in 0.1.19.)

## render_to_image outside test-support

`render_to_image` (and, on this platform, the code it calls) is compiled without the `test-support` feature, so an
application can draw a window that is never shown into an image. Every other `test-support` item is unchanged.
