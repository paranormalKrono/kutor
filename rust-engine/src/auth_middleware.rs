use axum::{
    body::Body,
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::sync::Arc;
use tracing::{instrument, warn};

use crate::app::AppError;
use crate::config::AppConfig;
use crate::types::enums::UserRole;
use crate::types::ids::UserId;

/// Claims из JWT-токена.
/// В продакшене лучше использовать String для роли и парсить вручную,
/// чтобы не ломать токены при рефакторинге enum.
#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: i64,     // user_id
    pub role: String, // "user", "moderator", "admin"
    pub exp: i64,     // expiration (unix timestamp)
    pub iat: i64,     // issued at
}

/// Middleware проверки JWT.
/// Используется с `from_fn_with_state` для доступа к конфигу.
#[instrument(skip(cfg, req, next))]
pub async fn auth_middleware(
    State(cfg): State<Arc<AppConfig>>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    // 1. Извлечение заголовка
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .ok_or_else(|| AppError::Auth("Missing Authorization header".into()))?
        .to_str()
        .map_err(|_| AppError::Auth("Invalid Authorization header encoding".into()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Auth("Invalid auth scheme. Expected 'Bearer <token>'".into()))?;

    // 2. Валидация и декодирование
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true; // Проверка срока действия включена по умолчанию
    validation.leeway = 10; // Допуск 10 сек для рассинхрона часов

    let decoding_key = DecodingKey::from_secret(cfg.jwt_secret.as_bytes());

    let token_data = decode::<Claims>(token, &decoding_key, &validation).map_err(|err| {
        // Классификация ошибок для клиента
        match err.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => {
                warn!("Expired JWT token");
                AppError::Auth("Token expired".into())
            }
            jsonwebtoken::errors::ErrorKind::InvalidToken => {
                warn!("Invalid JWT signature or structure");
                AppError::Auth("Invalid token".into())
            }
            _ => {
                warn!("JWT verification failed: {:?}", err);
                AppError::Auth("Token verification failed".into())
            }
        }
    })?;

    // 3. Парсинг роли (безопасная конвертация String → Enum)
    let role = token_data
        .claims
        .role
        .parse::<UserRole>()
        .map_err(|_| AppError::Auth(format!("Unknown role: {}", token_data.claims.role)))?;

    let user_id = UserId(token_data.claims.sub);

    // 4. Внедрение в контекст запроса
    // Теперь хендлеры могут извлекать UserId и UserRole через FromRequestParts
    req.extensions_mut().insert(user_id);
    req.extensions_mut().insert(role);

    // 5. Передача управления дальше
    Ok(next.run(req).await)
}

/// Утилитарный экстрактор для проверки прав (опционально)
/// Можно использовать в хендлерах: `RequireRole::<UserRole::Admin>`
pub struct RequireRole<const R: UserRole>;
// Реализация FromRequestParts для RequireRole опущена для краткости,
// но логика: проверить req.extensions().get::<UserRole>() == R, иначе Forbidden.
