//! Internal `parse` package: parser-specific code lives here and only here.
//!
//! Nothing in this module is `pub` at the crate root - `mod parse;` in `lib.rs`
//! is a private module, so `ParseAdapter` is unreachable from outside the
//! crate regardless of its own visibility. See `docs/DESIGN.ja.md`.

mod adapter;

pub(crate) use adapter::{parser_for, ParseAdapter};
