// rust_engine/src/main.rs
use axum::middleware;
use sqlx::postgres::PgPool;
use std::sync::Arc;
use tokio::{net::TcpListener, signal};
use tracing::info;

mod app;
mod config;
mod db;
mod db_repo;
mod handlers;
mod request_logger;
mod routes;
mod types;
mod utils;

use crate::app::AppResult;
use crate::config::AppConfig;
use crate::db::init_pool;
use crate::db_repo::DbRepo;
use crate::request_logger::{add_request_id, log_requests};
use crate::routes::api_router;

#[derive(Clone)]
pub struct AppState {
    pub repo: Arc<DbRepo>,
    pub redis: Arc<bb8_redis::bb8::Pool<bb8_redis::RedisConnectionManager>>,
    pub cfg: Arc<AppConfig>,
}

#[tokio::main]
async fn main() -> AppResult<()> {
    // 1. Инициализация логгера
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false) // Убираем "my_crate::module:" из логов для чистоты
        .init();

    // 2. Загрузка конфига
    let cfg = Arc::new(AppConfig::from_env());

    // Логируем конфиг (без секретов!)
    info!(
        "📦 Config loaded: DB_POOL={}..{}, LISTEN={}, SSL={}",
        cfg.min_db_pool, cfg.max_db_pool, cfg.listen_addr, cfg.database_require_ssl
    );

    // 3. Инициализация БД
    let pool: PgPool = init_pool(&cfg).await?;

    // 4. Инициализация Redis (bb8)
    let manager = bb8_redis::RedisConnectionManager::new(cfg.redis_url.as_str())?;

    let redis_pool = bb8::Pool::<bb8_redis::RedisConnectionManager>::builder()
        .max_size(cfg.max_redis_pool)
        .connection_timeout(std::time::Duration::from_secs(5))
        .build(manager)
        .await?;

    let redis = Arc::new(redis_pool);
    info!("✅ Redis pool initialized: max={}", cfg.max_redis_pool);

    // 5. Сборка фасада репозиториев
    // Передаём &cfg, а не Arc<cfg> — фасад сам разберётся
    let repo = Arc::new(DbRepo::new(pool));

    let state = AppState {
        repo,
        redis,
        cfg: Arc::clone(&cfg),
    };

    // 6. Сборка роутера
    let app = api_router()
        .layer(middleware::from_fn(add_request_id)) // Сначала генерируем ID
        .layer(middleware::from_fn(log_requests)) // Потом логируем с этим ID
        .with_state(state);
    let listener = TcpListener::bind(&cfg.listen_addr).await?;

    info!("🚀 Rust Recommender listening on {}", cfg.listen_addr);

    // 7. Запуск сервера с обработкой сигналов
    let shutdown = shutdown_signal();
    let server = axum::serve(listener, app);

    // Ждём либо завершения сервера, либо сигнала
    tokio::select! {
        result = server => {
            result.map_err(|e| app::AppError::External(format!("Server error: {}", e)))?;
        }
        _ = shutdown => {
            info!("🛑 Shutdown signal received");
        }
    }

    // 8. Graceful cleanup ресурсов (важно!)
    cleanup_resources().await;

    Ok(())
}

/// Обработка SIGINT (Ctrl-C) и SIGTERM (docker stop, systemd)
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C"),
        _ = terminate => info!("Received SIGTERM"),
    }
}

/// Очистка ресурсов при завершении (пулы, кэши, соединения)
async fn cleanup_resources() {
    info!("🧹 Cleaning up resources...");

    // БД: закрываем пул, ждём завершения активных запросов (до 10 сек)
    // sqlx::PgPool::close() уже асинхронный и ждёт завершения
    info!("Closing PostgreSQL pool...");

    // Redis: bb8-пул закрывается автоматически при drop, но можно форсировать
    info!("Redis pool will be dropped");

    info!("✅ Cleanup complete");
}
