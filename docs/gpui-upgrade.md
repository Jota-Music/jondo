# Upgrading GPUI Kit

Jondo uses GPUI Kit 1.0.0 with GPUI Fast 0.1.23 on desktop and Android.
Rust 1.100 provides the stable DropGuard and trim_prefix APIs used by this
release. The project toolchain file selects it locally.

## Keeping the builds aligned

- Disable the default Kit features to avoid selecting the standard GPUI
  backend. Enable gpui-fast, component, assets and x11. The platform crate
  enables Wayland too.
- Keep the GPUI Fast core and renderer pins in vendor/gpui-mobile aligned
  with Kit. The Android accessibility bridge uses accesskit_android 0.9.1
  for AccessKit 0.25 and JNI 0.21.
- The integration tests import gpui-fast as gpui so the test macro can resolve
  its absolute crate path. Drive animation callbacks with simulate_next_frame
  before drawing each test frame.

## Local changes to carry forward

- In vendor/gpui-component/src/root.rs, return the surface from decorate.
  Jondo owns its window edges and resize handles.
- In vendor/gpui-fast-wgpu/src/wgpu_renderer.rs, keep resize_pending. Record
  the new size and clear Fast's tile cache on resize. Configure the ready
  surface once before drawing. The upstream renderer already tries Vulkan
  before loading GL when adapter selection allows it.
- In vendor/gpui-mobile, preserve Jondo's platform integration. The fallback
  atlas keeps tile metadata and tracks glyph invalidation until a surface
  exists. Android touch input uses dispatch time.

## Verification

Run the following with the Android NDK configured.

```sh
cargo check --locked --all-targets
cargo test --locked --all-targets
cargo ndk -t arm64-v8a -P 26 check --locked --lib
cargo ndk -t x86_64 -P 26 check --locked --lib
```

Check window resizing, sheet gestures, the on-screen keyboard and resume
on hardware before shipping.
