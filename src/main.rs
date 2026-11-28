// Import the config module
mod config;
mod graphql;
mod payloads;
mod services;
mod router;
mod store;

use std::path::Path;
use tracing::{info};

use crate::store::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let config_path = "config.yaml".to_string();
    let state = AppState::load_or_create(Path::new(&config_path));
    
    router::serve_routes(state).await;

    Ok(())
}
