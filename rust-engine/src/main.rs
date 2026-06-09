// rust_engine/src/main.rs

use sqlx::postgres::PgPool;
use std::sync::Arc;
use tracing::info;

pub mod app;
pub mod db;
pub mod services;
pub mod types;
pub mod workers;

use crate::app::app_error::{AppError, AppResult};
use crate::app::cache::CacheManager;
use crate::app::config::AppConfig;
use crate::app::{AppMode, AppState};
use crate::db::{init_pool, DbRepo};
use crate::services::ServiceLayer;
use crate::types::ids::ChannelId;
use crate::workers::osint_worker::OsintWorker;

#[tokio::main]
async fn main() -> AppResult<()> {
    // 1. Инициализация логгера
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .with_target(false)
        .init();

    // 2. Загрузка конфига
    let cfg = Arc::new(AppConfig::from_env());

    // Логируем конфиг (без секретов!)
    info!(
        "📦 Config loaded: DB_POOL={}..{}, LISTEN={}, SSL={}",
        cfg.min_db_pool, cfg.max_db_pool, cfg.listen_addr, cfg.database_require_ssl
    );

    // 3. Инфраструктура: БД + Redis
    let pool: PgPool = init_pool(&cfg).await?;
    let redis_pool = crate::app::utils::init_redis_pool(&cfg).await?;

    let redis = Arc::new(redis_pool);
    info!("✅ Redis pool initialized: max={}", cfg.max_redis_pool);

    // 4. Сборка фасада репозиториев.
    let db_repo = DbRepo::new(pool.clone());

    let cache = CacheManager::new(redis.clone());

    // 5. Создаём контейнер сервисов (единая точка!)
    let services = ServiceLayer::new(db_repo.clone(), cache.clone(), ChannelId::OSINT_SOURCE);

    if cfg.osint {
        let worker = OsintWorker::new(services.osint.clone(), 30); // опрос каждые 30 сек
        tokio::spawn(async move { worker.run().await });
        info!("🔧 OSINT worker spawned");
    }

    // Запуск воркера в отдельной задаче
    let state = AppState {
        pool,
        cache,
        services: Arc::new(services),
        cfg: Arc::clone(&cfg),
    };

    // 6. Запуск в зависимости от режима
    match cfg.mode {
        AppMode::Http => {
            crate::app::server_http::run(state).await?;
        }
        AppMode::Bot => {
            crate::app::server_bot::run(state).await?;
        }
        AppMode::Both => {
            // Запускаем оба сервера параллельно
            let http_handle = tokio::spawn(crate::app::server_http::run(state.clone()));
            let bot_handle = tokio::spawn(crate::app::server_bot::run(state));

            // Ждём любой из них (если один упадёт — останавливаем всё)
            tokio::select! {
                result = http_handle => {
                    match result {
                        // Задача завершилась, возвращаем её результат (внутренний Result)
                        Ok(inner_result) => inner_result?,
                        // Задача упала/паниковала (JoinError)
                        Err(e) => return Err(AppError::Internal(format!("HTTP server task crashed: {}", e))),
                    }
                }
                result = bot_handle => {
                    match result {
                        Ok(inner_result) => inner_result?,
                        Err(e) => return Err(AppError::Internal(format!("Telegram bot task crashed: {}", e))),
                    }
                }
            }
        }
    }

    // 6. Graceful shutdown
    crate::app::utils::cleanup_resources().await;
    Ok(())
}
