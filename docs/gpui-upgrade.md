# Upgrading GPUI Kit

Today the build uses `gpui-kit 0.9.0` (which pins `gpui-pre =0.3.11`). The latest
published is `0.12.0` (`gpui-pre =0.3.15`).

Two things keep it there:

1. `gpui-kit = "0.9"` is a minor range, so `cargo update` can never reach 0.12.
   The bump is a manifest edit, not a lockfile refresh.
2. `gpui-pre 0.3.15` uses std features that are still unstable on the current
   stable toolchain (`mem::DropGuard`, issue #144426, and `str::trim_prefix`,
   issue #142312). On stable 1.99 it fails to compile. Nightly 1.101 builds it.

## The whole upgrade, measured

Done once on a scratch copy with nightly 1.101: `cargo check --all-targets`
clean, and the test suite reports the same 308 passed / 26 failed as on 0.9
(the 26 are the headless paint assertions this machine cannot satisfy).

Manifest:

- `gpui-kit = "0.12"`.
- dev-dependency `gpui_pre` → `=0.3.15`.

Vendored crates, in this order:

- `vendor/gpui-component`: copy 0.12.0 and drop the CSD padding again in
  `src/root.rs` (`window_border().child(surface)` → `surface`).
- `vendor/gpui-pre-wgpu`: copy 0.3.15 and re-apply `first_context` /
  `instance_with`; the surrounding code is identical to 0.3.11 (see
  `PATCH.md`). `tests/build.rs` fails if this one is missed.
- `vendor/gpui-mobile`: change its two `gpui-pre` / `gpui-pre-wgpu` pins to
  `=0.3.15`.

Application code — five edits, all mechanical:

- Delete the four `impl IntoElement` blocks for `Ring`
  (`src/app/views/player/disc.rs`), `Bar` (`src/shared/ui/views/components/progress.rs`),
  `Bar<H>` (`src/shared/ui/views/components/scroll.rs`) and `Touch`
  (`src/shared/ui/views/reorder.rs`). 0.3.15 has a blanket
  `impl<T: Element> IntoElement for T`, so the neighbouring `impl Element`
  already provides what these blocks did.
- `gpui::Path<Pixels>` → `gpui::Path` in `src/app/views/player/disc.rs`: the
  type lost its generic parameter.
- Add `current_desktop: std::env::var_os("XDG_CURRENT_DESKTOP")` to the
  `GraphicalEnvironment` built in `src/main.rs`.
- Drop `IntoElement` from the imports the four deleted blocks left unused.

## When to do it

When a stable toolchain carries the two std features (Rust 1.100 or later), or
when this project is willing to build on nightly. Until then 0.9 stays.
