# gpui-fast-apple render_to_image patch

Commit `066755f` imports the published `gpui-fast-apple` 0.1.19 crate unchanged from crates.io (archive checksum
`3688b6fbeaf1c0d06f7f1aad62a9f8014d65f83e9f88f47ff5fbd3d08a2657a2`).

The second commit is the only source delta: `MetalRenderer::render_to_image`, the offscreen render and texture
readback it calls, and their imports are compiled without the `test-support` feature, so an application can draw a
window that is never shown into an image. Every other `test-support` and `bench-support` item is unchanged, including
`framebufferOnly`, which stays as it was.
