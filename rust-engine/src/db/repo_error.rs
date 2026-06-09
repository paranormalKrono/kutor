// src/db/repo_error.rs
use crate::app::app_error::AppError;
use crate::types::enums::EventStatus;
use crate::types::ids::{ChannelId, EventId, TagId, UserId};

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    // ===== 👤 UserRepo =====
    #[error("User not found: {0}")]
    UserNotFound(UserId),
    #[error("User already exists: {0}")]
    UserDuplicate(UserId),
    #[error("User vector not initialized: {0}")]
    UserVectorNotInitialized(UserId),

    // ===== 🎫 EventRepo =====
    #[error("Event not found: {0}")]
    EventNotFound(EventId),
    #[error("Event validation failed: {0}")]
    EventInvalidDate(String),
    #[error("Event status conflict: {0} is {1}")]
    EventStatusConflict(EventId, EventStatus),

    // ===== 🔍 RecommendationRepo =====
    #[error("Rec vector invalid dimension: got {0}, expected 32")]
    RecBadDimension(usize),
    #[error("Rec engine: empty input")]
    RecEmptyInput,
    #[error("Rec engine: convergence failed")]
    RecConvergenceFailed,
    #[error("Rec prototype not found for user {0}")]
    RecPrototypeNotFound(UserId),

    // ===== 👥 SocialRepo =====
    #[error("Social interaction not found: user {0}, event {1}")]
    SocialNotFound(UserId, EventId),
    #[error("Social interaction already exists: user {0}, event {1}")]
    SocialDuplicate(UserId, EventId),

    // ===== 🔐 ModerationRepo =====
    #[error("Moderation: event {0} is pending review")]
    ModerationPending(EventId),
    #[error("Moderation: user {0} is banned")]
    ModerationUserBanned(UserId),

    // ===== 🔎 OsintRepo =====
    #[error("OSINT: source validation failed for {0}")]
    OsintSourceInvalid(String),
    #[error("OSINT: duplicate content detected: {0}")]
    OsintDuplicate(String),

    // ===== 🔔 NotificationRepo =====
    #[error("Notification: user {0} has notifications disabled")]
    NotificationDisabled(UserId),
    #[error("Notification: rate limit exceeded for user {0}")]
    NotificationRateLimited(UserId),

    // ===== 🖼️ MediaRepo =====
    #[error("Media not found: {0}")]
    MediaNotFound(i64),
    #[error("Media upload failed: {0}")]
    MediaUploadFailed(String),
    #[error("Media type unsupported: {0}")]
    MediaUnsupportedType(String),

    // ===== 🧭 PrototypeRepo =====
    #[error("Prototype not found: {0}")]
    PrototypeNotFound(i64),
    #[error("Prototype vector invalid: {0}")]
    PrototypeInvalidVector(String),

    // ===== 💾 Общие (БД) =====
    #[error("Storage: {0}")]
    Storage(#[from] sqlx::Error),
}

impl From<RepoError> for AppError {
    fn from(err: RepoError) -> Self {
        match err {
            // ── 404 Not Found ─────────────────────────────
            RepoError::UserNotFound(id) => AppError::NotFound(format!("User #{} not found", id.0)),
            RepoError::EventNotFound(id) => {
                AppError::NotFound(format!("Event #{} not found", id.0))
            }
            RepoError::SocialNotFound(uid, eid) => AppError::NotFound(format!(
                "Interaction not found: user #{}, event #{}",
                uid.0, eid.0
            )),
            RepoError::MediaNotFound(id) => AppError::NotFound(format!("Media #{} not found", id)),
            RepoError::PrototypeNotFound(id) => {
                AppError::NotFound(format!("Prototype #{} not found", id))
            }

            // ── 409 Conflict ──────────────────────────────
            RepoError::UserDuplicate(id) => {
                AppError::Conflict(format!("User #{} already exists", id.0))
            }
            RepoError::SocialDuplicate(uid, eid) => AppError::Conflict(format!(
                "Interaction already exists: user #{}, event #{}",
                uid.0, eid.0
            )),
            RepoError::EventStatusConflict(id, status) => AppError::Conflict(format!(
                "Event #{} cannot be modified: status={}",
                id.0, status
            )),

            // ── 400 Validation / BadRequest ───────────────
            RepoError::EventInvalidDate(msg) => {
                AppError::Validation(format!("Event date: {}", msg))
            }
            RepoError::RecBadDimension(dim) => {
                AppError::Validation(format!("Vector dimension: expected 32, got {}", dim))
            }
            RepoError::RecEmptyInput => {
                AppError::Validation("Recommendation input is empty".into())
            }
            RepoError::OsintSourceInvalid(src) => {
                AppError::Validation(format!("Invalid OSINT source: {}", src))
            }
            RepoError::OsintDuplicate(content) => {
                AppError::Validation(format!("Duplicate OSINT content: {}", content))
            }
            RepoError::MediaUnsupportedType(ty) => {
                AppError::Validation(format!("Unsupported media type: {}", ty))
            }
            RepoError::PrototypeInvalidVector(msg) => {
                AppError::Validation(format!("Prototype vector: {}", msg))
            }

            // ── 403 Forbidden ─────────────────────────────
            RepoError::ModerationUserBanned(uid) => {
                AppError::Forbidden(format!("User #{} is banned", uid.0))
            }
            RepoError::NotificationDisabled(uid) => {
                AppError::Forbidden(format!("User #{} has notifications disabled", uid.0))
            }

            // ── 429 Rate Limited ──────────────────────────
            RepoError::NotificationRateLimited(uid) => {
                AppError::RateLimited(format!("User #{} exceeded notification limit", uid.0))
            }

            // ── 500 Internal / External ───────────────────
            RepoError::UserVectorNotInitialized(uid) => {
                AppError::Internal(format!("User vector not initialized #{}", uid.0))
            }
            RepoError::RecConvergenceFailed => {
                AppError::Internal("Recommendation engine convergence failed".into())
            }
            RepoError::RecPrototypeNotFound(uid) => {
                AppError::Internal(format!("Prototype not found for user #{}", uid.0))
            }
            RepoError::ModerationPending(id) => {
                AppError::Internal(format!("Event #{} is pending moderation", id.0))
            }
            RepoError::MediaUploadFailed(msg) => {
                AppError::External(format!("Media upload: {}", msg))
            }

            // ── БД ошибки (автоматическая конвертация) ─────
            RepoError::Storage(e) => AppError::Db(e),
        }
    }
}
