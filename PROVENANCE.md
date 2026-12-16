# gpui-fast core: an accessibility press reaches a control scrolled out of view

Commit `1fd882f` imports the published `gpui-fast` 0.1.19 crate unchanged from crates.io.

The published crate turns a press from VoiceOver, UI Automation or any other assistive technology into a mouse click at
the centre of the control's bounds. Those bounds ignore the clipping of the scroll containers around the control, so a
control scrolled out of view was reported as pressed while nothing happened, or another control under that point was
pressed instead.

- A control with a part in view is clicked at a point of that part that hit testing reaches, and one with something
  drawn over it is not clicked. This is https://github.com/longbridge/gpui-fast/pull/189, released after 0.1.19.
- A control with click listeners that is scrolled out of view runs them, as Enter does on a focused control. #189 leaves
  this case doing nothing.

Drop the first part when the consumer moves past 0.1.19.

## render_to_image outside test-support

`render_to_image` (and, on this platform, the code it calls) is compiled without the `test-support` feature, so an
application can draw a window that is never shown into an image. Every other `test-support` item is unchanged.
