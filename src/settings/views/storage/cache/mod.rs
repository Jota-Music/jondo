//! The cache: what the app can fetch again, one file per entity.
//!
//! Jota keeps the same shape on disk: a file per name under `cache/`, with a
//! small envelope holding when it was saved, when it expires and a fingerprint
//! of the value. The helpers here read, write, walk and trim those files, so
//! the features keep their own shape where it matters (a cover is a JPEG, not
//! a JSON envelope) and share the rest.

pub mod wire;

mod store;

pub use store::*;
