# Vendored: the GPU is opened on the primary backends, and a resize does not
# rebuild the swapchain for every configure

A copy of `gpui-pre-wgpu` 0.3.11 with two changes. Everything else is identical
to crates.io.

## What it changes

### Open on the primary backends first

Upstream builds a single wgpu instance with `VULKAN | GL` and enumerates
`Backends::all()`. Enabling the GL backend initializes that driver stack on the
spot — the vendor shader compiler and the Mesa software fallback — and it stays
resident for the life of the process even when Vulkan is what paints. Here that
is ~56 MB of resident code and ~10 MB of anonymous memory for nothing.

This copy asks the primary backends alone first, and reaches for GL only when
no primary adapter can configure the surface.

- `src/wgpu_context.rs`: `WgpuContext::instance_with(backends, display)`.
- `src/wgpu_renderer.rs`: `WgpuRenderer::first_context` tries
  `Backends::PRIMARY`, then `Backends::SECONDARY`.

Measured on a 1920x1080 window with an NVIDIA RTX 3080 (proprietary driver),
medians of five launches: 213 852 kB → 157 060 kB RSS, 51 400 kB → 41 428 kB
anonymous. The adapter selected is the same; nothing visible changes.

### Coalesce a resize to one surface configure per frame

Upstream `WgpuRenderer::update_drawable_size` destroys the path textures,
polls the device and calls `surface.configure` on every call. The platforms
call it from the window's configure/bounds handler, so an interactive resize
— which delivers a configure per pointer move, hundreds per second — rebuilds
and tears down the swapchain hundreds of times per second. Each rebuild costs
milliseconds on the main thread, so the frames the resize was meant to show
are almost never drawn: dragging the edge drops the window to a handful of
frames per second.

This copy only records the size in `update_drawable_size` (two integers and a
`resize_pending` flag) and applies it once at the top of `draw`, right before
the frame that paints it. The last size of a burst wins, which is the one the
frame needs.

- `src/wgpu_renderer.rs`: `resize_pending`, `apply_pending_resize`, and the
  `draw` prologue.

Measured on the same machine, resizing the window continuously for 5 seconds
through XWayland (900x700 to 1100x800, ~440 configures per second):

| | frames drawn | surface configures |
| --- | --- | --- |
| upstream | 5 | 1104 |
| this copy | 473 | 275 |

Frame interval during the drag fell from ~1 s to 5.4 ms; the window paints
while the edge is being dragged instead of after it is dropped.

## Why it is vendored instead of sent upstream

`gpui-pre` still does both things in 0.3.15. There is no environment variable
or public API to pick the backend, and `update_drawable_size` is called by the
platform crates the app does not vendor.

## Updating gpui-pre

The patch only applies while the vendored version satisfies what `gpui-kit`
pins, and `gpui-kit` pins `gpui-pre` exactly (0.9.0 → `=0.3.11`, 0.9.1 →
`=0.3.12`). After a bump that moves `gpui-pre`:

1. Copy the new crate over this directory (`~/.cargo/registry/src/*/gpui-pre-wgpu-<version>`).
2. Re-apply the edits: `instance_with` in `wgpu_context.rs`, `first_context`
   and the deferred resize in `wgpu_renderer.rs` (`resize_pending`,
   `apply_pending_resize`, and its call at the top of `draw`).
3. `cargo build`, then check `tests/build.rs` — `the_vendored_renderer_is_the_one_that_builds`
   fails if Cargo fell back to crates.io, and the log line from `select_adapter`
   must not mention a GL adapter.
