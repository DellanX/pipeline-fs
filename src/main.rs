// Import the config module
mod config;
mod graphql;
mod migration;
mod payloads;
mod services;
mod router;
mod store;
mod traits;

use std::path::Path;

use crate::store::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let config_path = "config.yaml".to_string();
    let state = AppState::load_or_create(Path::new(&config_path));

    // Start background migration scheduler (cron/schedule/interval/on_start triggers).
    migration::scheduler::start_scheduler(state.clone());

    router::serve_routes(&state).await;

    Ok(())
}
