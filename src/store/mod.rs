use std::sync::{Arc, RwLock};

use crate::config::pipeline::PipelineConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<RwLock<PipelineConfig>>,
}
