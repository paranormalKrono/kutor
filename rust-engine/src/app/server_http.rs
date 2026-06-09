// rust_engine/src/app/server_http.rs
use axum::Router;
use tokio::net::TcpListener;
use tracing::info;

pub mod handlers;
pub mod middleware;
pub mod requests;
pub mod routes;

use crate::app::utils;
use crate::app::{app_error::AppError, server_http::routes::api_router};

use super::{app_error::AppResult, AppState};

pub async fn run(state: AppState) -> AppResult<()> {
    // 6. Сборка роутера
    let app = router(state.clone()); // Потом логируем с этим ID
    let listener = TcpListener::bind(&state.cfg.listen_addr)
        .await
        .map_err(|e| {
            crate::app::app_error::AppError::External(format!(
                "Failed to bind {}: {}",
                state.cfg.listen_addr, e
            ))
        })?;

    info!("🚀 HTTP server listening on {}", state.cfg.listen_addr);

    // 7. Запуск сервера с обработкой сигналов
    let shutdown = utils::shutdown_signal();
    let server = axum::serve(listener, app);

    // Ждём либо завершения сервера, либо сигнала
    tokio::select! {
        result = server => {
            result.map_err(|e| AppError::External(format!("Server error: {}", e)))?;
        }
        _ = shutdown => {
            info!("🛑 Shutdown signal received");
        }
    }

    Ok(())
}

fn router(state: AppState) -> Router {
    Router::new()
        // Ваши роуты
        .nest("/api/v1", api_router(state.clone()))
        .with_state(state)
        // Middleware: tracing, cors, compression
        .layer(tower_http::trace::TraceLayer::new_for_http())
}
