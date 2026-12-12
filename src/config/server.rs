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
}

impl ServerConfig {
    /// Origins the router should allow, honoring an explicit configuration.
    pub fn allowed_cors_origins(&self) -> Vec<String> {
        match &self.cors_origins {
            Some(origins) => origins.clone(),
            None => DEFAULT_CORS_ORIGINS.iter().map(|o| o.to_string()).collect(),
        }
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: None,
            cors_origins: None,
        }
    }
}
