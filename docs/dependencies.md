# Dependencies

What is current, and what is deliberately held.

## Held, and why

| Crate | Held at | Why |
| --- | --- | --- |
| `gpui-kit` | 0.9.0 | 0.12 needs `gpui-pre 0.3.15`, which uses `std::mem::DropGuard` and `str::trim_prefix` — unstable until Rust 1.100. See `gpui-upgrade.md` |
| `reqwest` | 0.12 | 0.13 defaults its TLS provider to `aws-lc-rs`, whose C source trips an internal compiler error in GCC 16 (`c_addr_space_name`). The 0.12 line still receives patches |
| `protobuf` | 3 | `librespot-protocol 0.8` generates code against protobuf 3; 4 breaks those types |
| `windows-sys` | 0.52 | Windows-only. Bumping needs a cross-check that this machine cannot run: `x86_64-w64-mingw32-gcc` is not installed |
| `vergen` | 9.0.6 | `vergen 9.1.0` moved to `vergen-lib 9` while `vergen-gitcl 1.0.8` still links `vergen-lib 0.1`, so two `vergen_lib` traits meet in one graph and librespot's build script stops compiling. `tests/build.rs` fails if the lockfile ever carries the bump |

`cargo update` re-resolves `vergen` on its own, so after any update run:

```
cargo update -p vergen --precise 9.0.6
```

## Minimum Rust version

`rust-version` is 1.99, the toolchain the release is built and measured with.
It was 1.88, which held twelve packages back to their last 1.88-compatible
release for no benefit: CI builds with `dtolnay/rust-toolchain@stable`.
