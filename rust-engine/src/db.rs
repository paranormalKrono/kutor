// rust_engine/src/db.rs

use sqlx::postgres::{PgConnectOptions, PgPoolOptions, PgSslMode};
use sqlx::ConnectOptions;
use std::time::Duration;
use thiserror::Error;
use tracing::{error, info};

pub mod event;
pub mod media;
pub mod moderation;
pub mod notification;
pub mod osint;
pub mod prototype;
pub mod recommendations;
pub mod repo_error;
pub mod social;
pub mod user;

pub use event::EventRepo;
pub use media::MediaRepo;
pub use moderation::ModerationRepo;
pub use notification::NotificationRepo;
pub use osint::OsintRepo;
pub use prototype::PrototypeRepo;
pub use recommendations::RecommendationRepo;
pub use social::SocialRepo;
pub use user::UserRepo;

use crate::app::app_error::{AppError, AppResult};
use crate::app::config::AppConfig;

#[derive(Clone)]
pub struct DbRepo {
    pub event: EventRepo,
    pub recommendations: RecommendationRepo,
    pub social: SocialRepo,
    pub user: UserRepo,
    pub moderation: ModerationRepo,
    pub osint: OsintRepo,
    pub notification: NotificationRepo,
    pub media: MediaRepo,
    pub prototype: PrototypeRepo,
}

impl DbRepo {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            event: EventRepo::new(pool.clone()),
            recommendations: RecommendationRepo::new(pool.clone()),
            social: SocialRepo::new(pool.clone()),
            user: UserRepo::new(pool.clone()),
            moderation: ModerationRepo::new(pool.clone()),
            osint: OsintRepo::new(pool.clone()),
            notification: NotificationRepo::new(pool.clone()),
            media: MediaRepo::new(pool.clone()),
            prototype: PrototypeRepo::new(pool.clone()),
        }
    }
}

/// Удобный алиас для репозиториев
pub type DbResult<T> = Result<T, DbError>;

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
    connect_opts = connect_opts.log_statements(tracing::log::LevelFilter::Debug);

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
