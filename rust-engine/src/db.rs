use log::LevelFilter;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::ConnectOptions; // Для метода .log_settings()
use std::time::Duration;
use thiserror::Error;
use tracing::{error, info};

use crate::app::{AppError, AppResult};
use crate::config::AppConfig;

/// Ошибки, специфичные для слоя доступа к данным.
/// Не знают про HTTP, только про БД.
#[derive(Error, Debug)]
pub enum DbError {
    #[error("Query failed: {0}")]
    QueryFailed(#[from] sqlx::Error),

    #[error("Record not found")]
    NotFound,

    #[error("Unique constraint violated: {0}")]
    UniqueViolation(String),

    #[error("Foreign key constraint violated: {0}")]
    FkViolation(String),

    #[error("Check constraint violated: {0}")]
    CheckViolation(String),

    #[error("Connection pool exhausted")]
    PoolExhausted,
}

pub async fn init_pool(cfg: &AppConfig) -> AppResult<sqlx::PgPool> {
    // 1. Сначала настраиваем ОПЦИИ СОЕДИНЕНИЯ (ConnectOptions)
    // Парсим URL, чтобы получить базовые настройки (хост, юзер, пасс)
    let mut connect_opts: PgConnectOptions = cfg.database_url.parse().map_err(|e| {
        error!("Failed to parse DATABASE_URL: {}", e);
        AppError::Config(format!("Invalid DATABASE_URL: {}", e))
    })?;

    // Настраиваем SSL (теперь это делается здесь)
    if cfg.database_require_ssl {
        connect_opts = connect_opts.ssl_mode(PgSslMode::Require);
    } else {
        connect_opts = connect_opts.ssl_mode(PgSslMode::Prefer);
    }

    // Отключаем кэш подготовленных выражений (важно для динамических QueryBuilder запросов)
    // В sqlx 0.7+ это метод на ConnectOptions
    connect_opts = connect_opts.statement_cache_capacity(0);

    // Настройка логирования самих SQL-запросов (опционально, но полезно для дебага)
    connect_opts = connect_opts.log_statements(LevelFilter::Debug);

    // 2. Теперь настраиваем ПУЛ (PoolOptions)
    let pool = PgPoolOptions::new()
        .max_connections(cfg.max_db_pool)
        .min_connections(cfg.min_db_pool)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .test_before_acquire(true)
        // ВАЖНО: используем connect_with, передавая настроенные опции
        .connect_with(connect_opts)
        .await
        .map_err(|e| {
            error!("Failed to connect to DB pool: {}", e);
            AppError::Db(e)
        })?;

    info!(
        "PostgreSQL pool initialized: max={} min={} ssl={}",
        cfg.max_db_pool, cfg.min_db_pool, cfg.database_require_ssl
    );

    Ok(pool)
}

pub async fn shutdown_pool(pool: &sqlx::PgPool) {
    info!("Closing PostgreSQL connection pool...");
    pool.close().await;
    info!("PostgreSQL pool closed");
}

// === Мост: DbError → AppError ===

impl From<DbError> for AppError {
    fn from(err: DbError) -> Self {
        match err {
            DbError::QueryFailed(e) => {
                // Логируем детали для разработчиков
                tracing::error!("DB_QUERY_ERROR: {:?}", e);
                // Клиенту даём безопасное сообщение
                AppError::Db(e)
            }
            DbError::NotFound => AppError::NotFound("Resource not found in database".into()),

            DbError::UniqueViolation(field) => {
                AppError::Conflict(format!("Resource already exists: {}", field))
            }

            DbError::FkViolation(_) => {
                AppError::Validation("Referenced resource does not exist".into())
            }

            DbError::CheckViolation(details) => {
                AppError::Validation(format!("Data validation failed: {}", details))
            }

            DbError::PoolExhausted => {
                tracing::error!("DB_POOL_EXHAUSTED");
                AppError::Internal("Database temporarily unavailable".into())
            }
        }
    }
}

// === Удобные конвертации (From-impls) ===

impl From<String> for AppError {
    fn from(msg: String) -> Self {
        // По умолчанию считаем строковую ошибку валидацией, но можно менять логику
        AppError::Validation(msg)
    }
}

impl From<&str> for AppError {
    fn from(msg: &str) -> Self {
        AppError::Validation(msg.to_string())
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

/// Удобный алиас для репозиториев
pub type DbResult<T> = Result<T, DbError>;
