use std::str::FromStr;

// rust_engine/src/app_result.rs
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Serialize;
use thiserror::Error;
use tracing::{error, warn};

use crate::types::enums::EntityType;

/// Стандартный тип результата для всего приложения
pub type AppResult<T> = Result<T, AppError>;

/// Структурированный ответ об ошибке для клиента
#[derive(Debug, Serialize)]
pub struct ErrorPayload {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error")]
    Db(#[from] sqlx::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("Authentication required")]
    Auth(String),

    #[error("External service error: {0}")]
    External(String),

    #[error("Internal server error: {0}")]
    Internal(String), // Добавлен контекст для дебага в логах

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Rate limit exceeded")]
    RateLimited,

    #[error("Forbidden: {0}")]
    Forbidden(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // Логируем детали для разработчиков, но не светим их клиенту
        let (status, error_msg, error_code, log_details) = match &self {
            AppError::Db(e) => {
                // Санитизация: не отдаём сырые ошибки БД клиенту
                let client_msg = sanitize_db_error(e);
                error!("DB_ERROR [internal]: {:?}", e); // Полный стек в логах
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    client_msg,
                    Some("db_error"),
                    true,
                )
            }
            AppError::NotFound(m) => {
                warn!("NOT_FOUND: {}", m);
                (StatusCode::NOT_FOUND, m.clone(), Some("not_found"), false)
            }
            AppError::Conflict(m) => {
                warn!("CONFLICT: {}", m);
                (StatusCode::CONFLICT, m.clone(), Some("conflict"), false)
            }
            AppError::Validation(m) => {
                // Валидация — это частая ошибка клиента, уровень warn, не error
                warn!("VALIDATION: {}", m);
                (
                    StatusCode::BAD_REQUEST,
                    m.clone(),
                    Some("validation"),
                    false,
                )
            }
            AppError::Auth(m) => {
                warn!("AUTH: {}", m);
                (StatusCode::UNAUTHORIZED, m.clone(), Some("auth"), false)
            }
            AppError::External(m) => {
                error!("EXTERNAL_SERVICE: {}", m);
                (
                    StatusCode::BAD_GATEWAY,
                    "Upstream service unavailable".to_string(),
                    Some("external"),
                    true,
                )
            }
            AppError::Internal(m) => {
                error!("INTERNAL: {}", m);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                    Some("internal"),
                    true,
                )
            }
            AppError::Config(m) => {
                error!("CONFIG: {}", m);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Configuration error".to_string(),
                    Some("config"),
                    true,
                )
            }
            AppError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "Rate limit exceeded".to_string(),
                Some("rate_limited"),
                false,
            ),
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, m.clone(), Some("forbidden"), false),
        };

        // Формируем ответ: клиент получает только безопасные данные
        let payload = ErrorPayload {
            error: error_msg,
            code: error_code,
            details: if log_details { None } else { None }, // Можно добавить details для Validation, если нужно
        };

        (status, Json(payload)).into_response()
    }
}

/// Санитизация ошибок БД: возвращает безопасное сообщение для клиента
fn sanitize_db_error(err: &sqlx::Error) -> String {
    match err {
        sqlx::Error::RowNotFound => "Resource not found".to_string(),
        sqlx::Error::Database(db_err) => {
            // Проверяем код ошибки PostgreSQL
            match db_err.code().as_deref() {
                Some("23505") => "Resource already exists".to_string(), // unique_violation
                Some("23503") => "Referenced resource not found".to_string(), // foreign_key_violation
                Some("23514") => "Data validation failed".to_string(),        // check_violation
                Some("23502") => "Required field is missing".to_string(),     // not_null_violation
                _ => "Database operation failed".to_string(), // Дефолтное безопасное сообщение
            }
        }
        _ => "Database operation failed".to_string(),
    }
}

impl FromStr for EntityType {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "event" => Ok(Self::Event),
            "channel" => Ok(Self::Channel),
            "comment" => Ok(Self::Comment),
            "media" => Ok(Self::Media),
            "venue" => Ok(Self::Venue),
            "user" => Ok(Self::User),
            _ => Err(AppError::Validation(format!("Invalid entity_type: {}", s))),
        }
    }
}
