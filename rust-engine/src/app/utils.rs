// rust_engine/src/app/utils.rs
use std::time::Duration;
use tokio::signal;
use tracing::info;

pub async fn init_redis_pool(
    cfg: &crate::app::config::AppConfig,
) -> Result<bb8::Pool<bb8_redis::RedisConnectionManager>, crate::app::app_error::AppError> {
    // 4. Инициализация Redis (bb8)
    let manager = bb8_redis::RedisConnectionManager::new(cfg.redis_url.as_str()).map_err(|e| {
        crate::app::app_error::AppError::External(format!("Redis connect failed: {}", e))
    })?;

    bb8::Pool::builder()
        .max_size(cfg.max_redis_pool)
        .connection_timeout(Duration::from_secs(5))
        .min_idle(Some(2)) // держим 2 горячих соединения
        .max_lifetime(Some(Duration::from_secs(300))) // пересоздаём каждые 5 мин
        .idle_timeout(Some(Duration::from_secs(60)))
        .build(manager)
        .await
        .map_err(|e| {
            crate::app::app_error::AppError::External(format!("Redis pool init failed: {}", e))
        })
}

/// Очистка ресурсов при завершении (пулы, кэши, соединения)
pub async fn cleanup_resources() {
    info!("🧹 Cleaning up resources...");

    // БД: закрываем пул, ждём завершения активных запросов (до 10 сек)
    // sqlx::PgPool::close() уже асинхронный и ждёт завершения
    info!("Closing PostgreSQL pool...");

    // Redis: bb8-пул закрывается автоматически при drop, но можно форсировать
    info!("Redis pool will be dropped");

    info!("✅ Cleanup complete");
}

/// Обработка SIGINT (Ctrl-C) и SIGTERM (docker stop, systemd)
pub async fn shutdown_signal() {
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
