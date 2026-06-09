pub mod config;
pub mod capture;
pub mod overlay;
pub mod ipc;

// Re-export for integration tests
pub use ipc::protocol;
pub use ipc::server;
