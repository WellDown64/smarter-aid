mod config;
mod capture;
mod overlay;
mod ipc;

// Re-export for integration tests
pub use ipc::protocol;
pub use ipc::server;

fn main() -> anyhow::Result<()> {
    env_logger::init();
    log::info!("SmarterAID daemon starting");
    Ok(())
}
