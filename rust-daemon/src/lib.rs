// Library crate: public API consumed by both the binary and integration tests.
// Items only used by tests will warn as dead_code in `cargo build` — that's expected.
#![allow(dead_code)]

pub mod config;
pub mod capture;
pub mod overlay;
pub mod ipc;

// Re-export for integration tests
pub use ipc::protocol;
pub use ipc::server;
