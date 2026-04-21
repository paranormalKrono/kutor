// src/request_logger.rs
use axum::{
    body::Body,
    http::{Request, Response},
    middleware::Next,
};
use std::time::Instant;
use tracing::{error, info, warn};
use uuid::Uuid;

/// Добавляет `x-request-id` для распределённого трейсинга
pub async fn add_request_id(mut req: Request<Body>, next: Next) -> Response<Body> {
    let request_id = Uuid::new_v4().to_string();
    req.headers_mut()
        .insert("x-request-id", request_id.parse().unwrap());
    next.run(req).await
}

/// Логирует запросы с таймингами и уровнями (warn для 4xx, error для 5xx)
pub async fn log_requests(req: Request<Body>, next: Next) -> Response<Body> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string();

    let start = Instant::now();
    let response = next.run(req).await;
    let duration = start.elapsed();
    let status = response.status().as_u16();

    // Умное логирование: не спамим логами при обычных ошибках клиента
    if status >= 500 {
        error!(
            "REQ [{}] {} {} → {} in {:?}",
            request_id, method, path, status, duration
        );
    } else if status >= 400 {
        warn!(
            "REQ [{}] {} {} → {} in {:?}",
            request_id, method, path, status, duration
        );
    } else {
        info!(
            "REQ [{}] {} {} → {} in {:?}",
            request_id, method, path, status, duration
        );
    }

    response
}
