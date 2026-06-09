use axum::{
    body::Body,
    extract::State,
    http::{header::AUTHORIZATION, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::{sync::Arc, time::Instant};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::app::{app_error::AppResult, config::AppConfig};
use crate::types::ids::UserId;
use crate::{app::app_error::AppError, types::enums::UserRole};

/// Claims из JWT-токена.
/// В продакшене лучше использовать String для роли и парсить вручную,
/// чтобы не ломать токены при рефакторинге enum.
#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: i64, // user_id
    pub role: UserRole,
    pub exp: i64, // expiration (unix timestamp)
    pub iat: i64, // issued at
}

// Вспомогательная функция: конвертирует нашу ошибку в ответ для Axum
fn auth_error(msg: &str) -> Response {
    // Логируем для разработчика
    warn!("Auth middleware error: {}", msg);

    // Возвращаем чистый JSON для клиента
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error": "unauthorized", "message": msg})),
    )
        .into_response()
}

pub async fn auth_middleware(
    State(cfg): State<Arc<AppConfig>>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    // 1. Извлечение заголовка (используем ? для краткости, но результат обрабатываем вручную)
    let auth_header = match req.headers().get(AUTHORIZATION) {
        Some(h) => match h.to_str() {
            Ok(s) => s,
            Err(_) => return auth_error("Invalid header encoding"),
        },
        None => return auth_error("Missing Authorization header"),
    };

    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) => t,
        None => return auth_error("Expected 'Bearer <token>'"),
    };

    // 2. Верификация токена
    let validation = Validation::new(Algorithm::HS256);
    let decoding_key = DecodingKey::from_secret(cfg.jwt_secret.as_bytes());

    let token_data = match decode::<Claims>(token, &decoding_key, &validation) {
        Ok(data) => data,
        Err(err) => {
            // Детальное логирование ошибки декодирования
            warn!("JWT verification failed: {:?}", err);
            return auth_error("Invalid or expired token");
        }
    };

    // 3. Парсинг роли
    let role = match token_data.claims.role.to_string().parse::<UserRole>() {
        Ok(r) => r,
        Err(e) => return auth_error(&e.to_string()),
    };

    let user_id = UserId(token_data.claims.sub);

    // 4. Внедрение в контекст запроса
    req.extensions_mut().insert(user_id);
    req.extensions_mut().insert(role);

    let response = next.run(req).await;

    // 5. Успех: передаём запрос дальше
    response
}

// Реализация FromRequestParts для RequireRole опущена для краткости,
// но логика: проверить req.extensions().get::<UserRole>() == R, иначе Forbidden.

/// Middleware-страж: разрешает доступ только админам и модераторам
pub async fn admin_guard(req: Request<Body>, next: Next) -> AppResult<Response> {
    let role = req
        .extensions()
        .get::<UserRole>()
        .ok_or_else(|| AppError::Internal("Auth middleware did not inject UserRole".into()))?;

    // Разрешаем только Admin или Moderator
    if !matches!(role, UserRole::Admin | UserRole::Moderator) {
        warn!("Forbidden access attempt for role: {:?}", role);
        return Err(AppError::Forbidden(
            "Admin or Moderator role required".into(),
        ));
    }

    Ok(next.run(req).await)
}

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
