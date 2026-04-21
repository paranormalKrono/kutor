// rust_engine/src/api/responses.rs
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{
    enums::{EntityType, ModerationStatus},
    ids::*,
};

// === EventBrief (для get_by_id, search, archive) ===
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct EventBrief {
    pub event_id: EventId,
    pub title: String,
    pub channel_id: ChannelId,
    pub channel_name: Option<String>,
    pub start_at: DateTime<Utc>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    pub cover_url: Option<String>,
    pub price_min: Option<String>,
    pub price_max: Option<String>,
    pub content_rating: Option<String>,
}

// === RecResp (для рекомендаций) ===
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct RecResp {
    pub event_id: EventId,
    pub title: String,
    pub channel_id: ChannelId,
    pub score: f64,
    pub start_at: DateTime<Utc>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

// === SearchResp (унифицированный ответ для поиска/архива/трендов) ===
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResp {
    pub items: Vec<EventBrief>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// Краткая карточка события (для списков)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventSummary {
    pub event_id: EventId,
    pub title: String,
    pub channel_id: ChannelId,
    pub start_at: DateTime<Utc>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    pub cover_url: Option<String>,
    // pub tags: Option<Vec<String>>, Под вопросом
}

/// Результат поиска (с пагинацией)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResults {
    pub items: Vec<EventSummary>,
    pub next_cursor: Option<String>, // для следующей страницы
    pub total: Option<u64>,          // None если count не запрашивался
}

/// Персонализированная рекомендация
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub event_id: EventId,
    pub title: String,
    pub channel_id: ChannelId,
    pub score: f64, // 0.0..1.0
    pub start_at: DateTime<Utc>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Ответ на логирование действия
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionLogged {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

// === Сырые данные для скоринга (не уходят в ответ) ===
#[derive(sqlx::FromRow, Debug, serde::Serialize)]
pub struct EventCandidate {
    pub event_id: EventId,
    pub title: String,
    pub channel_id: ChannelId,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    pub channel_score: Option<f64>,   // авторитет канала
    pub tag_match_count: Option<i32>, // сколько тегов совпало с профилем
}

/// Простой статус-ответ
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResponse {
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<&'static str>,
}

impl StatusResponse {
    pub fn ok() -> Self {
        Self {
            status: "ok",
            service: None,
        }
    }

    pub fn with_service(service: &'static str) -> Self {
        Self {
            status: "ok",
            service: Some(service),
        }
    }
}

/// Детальная информация о событии
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventDetail {
    pub event_id: EventId,
    pub title: String,
    pub description: Option<String>,
    pub channel_id: ChannelId,
    pub channel_name: String,
    pub start_at: DateTime<Utc>,
    pub end_at: Option<DateTime<Utc>>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    pub cover_url: Option<String>,
    pub tags: Option<Vec<String>>,
    pub ticket_url: Option<String>,
}

/// Тред комментариев
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentThread {
    pub event_id: EventId,
    pub comments: Vec<CommentItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentItem {
    pub comment_id: CommentId,
    pub author_handle: String,
    pub content: String,
    pub depth: u32,
    pub created_at: DateTime<Utc>,
    pub replies_count: Option<u32>,
}

/// Краткая информация об отзыве
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewSummary {
    pub review_id: ReviewId,
    pub event_id: EventId,
    pub rating: u8,
    pub review_type: String,
}

/// Галерея медиа
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaGallery {
    pub event_id: EventId,
    pub items: Vec<MediaItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub media_id: MediaId,
    pub file_url: String,
    pub file_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub created_at: DateTime<Utc>,
}

/// Список подписок пользователя
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionList {
    pub user_id: UserId,
    pub subscriptions: Vec<SubscriptionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionItem {
    pub channel_id: ChannelId,
    pub channel_title: String,
    pub subscribed_at: DateTime<Utc>,
}

/// Элемент очереди модерации
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModerationQueueItem {
    pub entity_type: String,
    pub entity_id: i64,
    pub submitted_by: Option<UserId>,
    pub submitted_at: DateTime<Utc>,
    pub status: String,
}

// === ModerationItem (для очереди модерации) ===
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ModerationItem {
    pub entity_type: EntityType, // enum: Event, Comment, Media, Channel
    pub entity_id: i64,
    pub title: Option<String>, // event.title или comment.content
    pub submitted_by: Option<UserId>,
    pub submitted_at: DateTime<Utc>,
    pub current_status: ModerationStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Ответ на планирование уведомления
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationScheduled {
    pub notification_id: i64,
    pub scheduled_at: DateTime<Utc>,
}

// === OkResp (универсальный успех для мутаций) ===
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OkResp {
    pub ok: bool,
}

// === CommentThreadResp (готовый тред для фронтенда) ===
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommentThreadResp {
    pub event_id: EventId,
    pub comments: Vec<CommentItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

// === MediaGalleryResp (галерея с пагинацией) ===
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaGalleryResp {
    pub event_id: EventId,
    pub items: Vec<MediaItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ScheduledResp {
    #[sqlx(rename = "notification_id")] // если в БД колонка notif_id
    pub notification_id: i64,
    pub scheduled_at: DateTime<Utc>,
}
