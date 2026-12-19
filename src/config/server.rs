use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

/// Browser origins allowed to call the HTTP API when the UI is served from a
/// separate dev server. Used only when `cors_origins` is not configured.
pub const DEFAULT_CORS_ORIGINS: &[&str] = &[
    "http://localhost:3000",
    "http://localhost:5173",
    "http://127.0.0.1:3000",
    "http://127.0.0.1:5173",
];

pub const DEFAULT_MIGRATION_LOCK_TIMEOUT_SECS: u64 = 600;

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject
)]
#[graphql(input_name = "ServerConfigInput")]
pub struct ServerConfig {
    pub port: Option<u16>,
    /// Allowed CORS origins. When unset, [`DEFAULT_CORS_ORIGINS`] is used.
    /// An explicitly empty list disables cross-origin requests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cors_origins: Option<Vec<String>>,
    /// Timeout (seconds) for per-node migration locks. Owners may extend while
    /// running; expired locks are reclaimable. Defaults to 10 minutes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migration_lock_timeout_secs: Option<u64>,
}

impl ServerConfig {
    /// Origins the router should allow, honoring an explicit configuration.
    pub fn allowed_cors_origins(&self) -> Vec<String> {
        match &self.cors_origins {
            Some(origins) => origins.clone(),
            None => DEFAULT_CORS_ORIGINS.iter().map(|o| o.to_string()).collect(),
        }
    }

    pub fn migration_lock_timeout(&self) -> u64 {
        self.migration_lock_timeout_secs
            .filter(|s| *s > 0)
            .unwrap_or(DEFAULT_MIGRATION_LOCK_TIMEOUT_SECS)
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: None,
            cors_origins: None,
            migration_lock_timeout_secs: None,
        }
    }
}
