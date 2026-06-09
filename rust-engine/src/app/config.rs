// rust_engine/src/config.rs
use axum::extract::FromRef;
use std::{env, sync::Arc};
use tracing::warn;

use crate::app::{AppMode, AppState};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub listen_addr: String,
    pub max_db_pool: u32,
    pub min_db_pool: u32,
    pub database_require_ssl: bool,
    pub db_connect_retries: u32,
    pub max_redis_pool: u32,
    pub jwt_secret: String,
    pub rec_cache_ttl_sec: u64,
    pub mode: AppMode,
    pub osint: bool,
}

impl FromRef<AppState> for Arc<AppConfig> {
    fn from_ref(input: &AppState) -> Self {
        Arc::clone(&input.cfg) // ✅ Just increments ref-count (atomic, ~10ns)
    }
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL is required"),

            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| {
                warn!("REDIS_URL not set, using default");
                "redis://localhost:6379".into()
            }),

            listen_addr: env::var("RUST_LISTEN_ADDR").unwrap_or_else(|_| {
                warn!("RUST_LISTEN_ADDR not set, using default");
                "0.0.0.0:3001".into()
            }),

            max_db_pool: env::var("MAX_DB_POOL")
                .unwrap_or_else(|_| "20".to_string())
                .parse::<u32>()
                .unwrap_or_else(|e| {
                    warn!("Invalid MAX_DB_POOL, using default: {}", e);
                    20
                }),

            min_db_pool: env::var("MIN_DB_POOL")
                .unwrap_or_else(|_| "2".to_string())
                .parse::<u32>()
                .unwrap_or_else(|e| {
                    warn!("Invalid MIN_DB_POOL, using default: {}", e);
                    2
                }),

            database_require_ssl: env::var("DATABASE_REQUIRE_SSL")
                .unwrap_or_else(|_| "true".to_string())
                .parse::<bool>()
                .unwrap_or_else(|e| {
                    warn!("Invalid DATABASE_REQUIRE_SSL, using default: {}", e);
                    true
                }),

            db_connect_retries: env::var("DB_CONNECT_RETRIES")
                .unwrap_or_else(|_| "3".to_string())
                .parse::<u32>()
                .unwrap_or_else(|e| {
                    warn!("Invalid DB_CONNECT_RETRIES, using default: {}", e);
                    3
                }),

            max_redis_pool: env::var("MAX_REDIS_POOL")
                .unwrap_or_else(|_| "20".to_string())
                .parse::<u32>()
                .unwrap_or_else(|e| {
                    warn!("Invalid MAX_REDIS_POOL, using default: {}", e);
                    20
                }),

            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET is required"),

            rec_cache_ttl_sec: env::var("REC_CASH_TTL")
                .unwrap_or_else(|_| "300".to_string())
                .parse::<u64>()
                .unwrap_or_else(|e| {
                    warn!("Invalid REC_CASH_TTL, using default: {}", e);
                    300
                }),

            mode: AppMode::Both,

            osint: env::var("OSINT")
                .unwrap_or_else(|_| "true".to_string())
                .parse::<bool>()
                .unwrap_or_else(|e| {
                    warn!("Invalid OSINT, using default: {}", e);
                    true
                }),
        }
    }
}
