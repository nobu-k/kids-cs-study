//! The cs-study local server.
//!
//! It serves the same static web UI as the pure web version and, in addition,
//! a small JSON API under `/api` that compiles and runs code for languages that
//! cannot run inside the browser (currently Rust). Python always runs in the
//! browser (Pyodide), in both versions.

pub mod app;
pub mod process;
pub mod rust_runner;
pub mod security;
