use crate::app::app_error::AppError;
// services/service_error.rs
use crate::db::repo_error::RepoError;
use crate::types::ids::{EventId, UserId};

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    // Пробрасываем ошибки репозитория (не теряем контекст)
    #[error("Repository: {0}")]
    Repo(#[from] RepoError),

    // ===== Авторизация / Права доступа =====
    #[error("Permission denied: user {0} cannot {1} event {2}")]
    PermissionDenied(UserId, &'static str, EventId),
    #[error("Authentication required")]
    AuthRequired,

    // ===== Бизнес-валидация =====
    #[error("Invalid filter: field '{field}' — {reason}")]
    InvalidFilter { field: &'static str, reason: String },
    #[error("Cannot search archived events via this endpoint")]
    CannotSearchArchived,
    #[error("Event is archived and cannot be modified: {0}")]
    EventArchived(EventId),

    // ===== Рекомендации =====
    #[error("Recommendation failed: {reason}")]
    RecommendationFailed { reason: String },
    #[error("User profile not initialized for recommendations: {0}")]
    UserProfileNotReady(UserId),

    // ===== OSINT / Парсинг =====
    #[error("OSINT parsing failed: {0}")]
    OsintParseFailed(String),
    #[error("OSINT deduplication failed: {0}")]
    OsintDedupFailed(String),

    // ===== Уведомления =====
    #[error("Notification dispatch failed: {0}")]
    NotificationDispatchFailed(String),
}

impl From<ServiceError> for AppError {
    fn from(err: ServiceError) -> Self {
        match err {
            // Пробрасываем ошибки репо (они уже имеют свой From<RepoError> for AppError)
            ServiceError::Repo(e) => AppError::from(e),

            // 401 Unauthorized
            ServiceError::AuthRequired => AppError::Auth("Authentication required".into()),

            // 403 Forbidden
            ServiceError::PermissionDenied(uid, action, eid) => AppError::Forbidden(format!(
                "User #{} cannot {} event #{}",
                uid.0, action, eid.0
            )),

            // 400 Validation / BadRequest
            ServiceError::InvalidFilter { field, reason } => {
                AppError::BadRequest(format!("Invalid filter '{}': {}", field, reason))
            }
            ServiceError::CannotSearchArchived => {
                AppError::BadRequest("Use archive endpoint for archived events".into())
            }
            ServiceError::EventArchived(id) => {
                AppError::BadRequest(format!("Event #{} is archived", id.0))
            }
            ServiceError::OsintParseFailed(msg) => {
                AppError::Validation(format!("OSINT parse: {}", msg))
            }
            ServiceError::OsintDedupFailed(msg) => {
                AppError::Validation(format!("OSINT dedup: {}", msg))
            }

            // 500 Internal / External
            ServiceError::UserProfileNotReady(uid) => AppError::Internal(format!(
                "User #{} profile not ready for recommendations",
                uid.0
            )),
            ServiceError::RecommendationFailed { reason } => {
                AppError::Internal(format!("Recommendation engine: {}", reason))
            }
            ServiceError::NotificationDispatchFailed(msg) => {
                AppError::External(format!("Notification dispatch: {}", msg))
            }
        }
    }
}
