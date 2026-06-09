// rust_engine/src/app/app_error.rs
use axum::{
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Serialize;
use teloxide::RequestError;
use thiserror::Error;
use tracing::{error, warn};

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

// Recommender(String) это «мусорное ведро»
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
    Internal(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Rate limit exceeded: {0}")]
    RateLimited(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Bad request: {0}")]
    BadRequest(String),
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
            AppError::RateLimited(m) => {
                error!("RATE_LIMITED: {}", m);
                (
                    StatusCode::TOO_MANY_REQUESTS,
                    "Rate limit exceeded".to_string(),
                    Some("rate_limited"),
                    false,
                )
            }
            AppError::Forbidden(m) => (StatusCode::FORBIDDEN, m.clone(), Some("forbidden"), false),

            AppError::BadRequest(m) => (
                StatusCode::BAD_REQUEST,
                m.clone(),
                Some("bad_request"),
                false,
            ),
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

impl From<RequestError> for AppError {
    fn from(err: RequestError) -> Self {
        match &err {
            RequestError::Api(api) => {
                // ApiError тоже реализует Display, но можно проверить тип
                let msg = format!("{}", api);
                if msg.contains("Too Many Requests") || msg.contains("retry after") {
                    AppError::RateLimited(format!("Telegram: {}", msg))
                } else if msg.contains("Forbidden") || msg.contains("blocked") {
                    AppError::Forbidden(format!("Telegram: {}", msg))
                } else {
                    AppError::External(format!("Telegram API: {}", msg))
                }
            }
            RequestError::Network(_) | RequestError::Io(_) => {
                AppError::External(format!("Telegram network: {}", err))
            }
            RequestError::MigrateToChatId(_) => {
                AppError::External(format!("Telegram migrate: {}", err))
            }
            _ => AppError::External(format!("Telegram: {}", err)),
        }
    }
}

// Redis (bb8)
impl From<bb8::RunError<redis::RedisError>> for AppError {
    fn from(err: bb8::RunError<redis::RedisError>) -> Self {
        AppError::External(format!("Redis pool error: {}", err))
    }
}

// Redis (прямая ошибка)
impl From<redis::RedisError> for AppError {
    fn from(err: redis::RedisError) -> Self {
        AppError::External(format!("Redis: {}", err))
    }
}

// Env vars
impl From<std::env::VarError> for AppError {
    fn from(err: std::env::VarError) -> Self {
        AppError::Config(format!("Environment variable: {}", err))
    }
}

// Axum JSON rejection
impl From<axum::extract::rejection::JsonRejection> for AppError {
    fn from(err: axum::extract::rejection::JsonRejection) -> Self {
        AppError::Validation(format!("Invalid JSON: {}", err.body_text()))
    }
}

// Axum Query rejection
impl From<axum::extract::rejection::QueryRejection> for AppError {
    fn from(err: axum::extract::rejection::QueryRejection) -> Self {
        AppError::Validation(format!("Invalid query parameters: {}", err.body_text()))
    }
}

// IO errors
impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::External(format!("IO error: {}", err))
    }
}

// Hyper server errors
impl From<hyper::Error> for AppError {
    fn from(err: hyper::Error) -> Self {
        AppError::External(format!("HTTP server error: {}", err))
    }
}

// Serde JSON errors (частая ошибка валидации)
impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Validation(format!("JSON serialization error: {}", err))
    }
}

// Chrono parse errors (даты)
impl From<chrono::ParseError> for AppError {
    fn from(err: chrono::ParseError) -> Self {
        AppError::Validation(format!("Invalid date format: {}", err))
    }
}

// Generic boxed error fallback
impl From<Box<dyn std::error::Error + Send + Sync>> for AppError {
    fn from(err: Box<dyn std::error::Error + Send + Sync>) -> Self {
        error!("UNEXPECTED_ERROR: {:?}", err);
        AppError::Internal(format!("Unexpected error: {}", err))
    }
}
