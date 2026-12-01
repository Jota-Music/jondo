# Vendored: one change in how the GPU is opened

A copy of `gpui-pre-wgpu` 0.3.11 with two files edited. Everything else is
identical to crates.io.

## What it changes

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

## Why it is vendored instead of sent upstream

`gpui-pre` still does this in 0.3.15. There is no environment variable or public
API to pick the backend, so the only lever is the renderer itself.

## Updating gpui-pre

The patch only applies while the vendored version satisfies what `gpui-kit`
pins, and `gpui-kit` pins `gpui-pre` exactly (0.9.0 → `=0.3.11`, 0.9.1 →
`=0.3.12`). After a bump that moves `gpui-pre`:

1. Copy the new crate over this directory (`~/.cargo/registry/src/*/gpui-pre-wgpu-<version>`).
2. Re-apply both edits: `instance_with` in `wgpu_context.rs`, `first_context`
   in `wgpu_renderer.rs`.
3. `cargo build`, then check `tests/build.rs` — `the_vendored_renderer_is_the_one_that_builds`
   fails if Cargo fell back to crates.io, and the log line from `select_adapter`
   must not mention a GL adapter.
