// rust_engine/src/app.rs

use crate::{
    app::{cache::CacheManager, config::AppConfig},
    services::ServiceLayer,
};
use sqlx::PgPool;
use std::sync::Arc;

pub mod app_error;
pub mod cache;
pub mod config;
pub mod metrics;
pub mod server_bot;
pub mod server_http;
pub mod utils;

// ===== Режим запуска =====
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Http,
    Bot,
    Both,
}

impl std::str::FromStr for AppMode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "http" => Ok(Self::Http),
            "bot" => Ok(Self::Bot),
            "both" => Ok(Self::Both),
            _ => Err(format!("Unknown mode: {}. Use http|bot|both", s)),
        }
    }
}

// ===== AppState =====
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub cache: CacheManager,
    pub services: Arc<ServiceLayer>,
    pub cfg: Arc<AppConfig>,
}
