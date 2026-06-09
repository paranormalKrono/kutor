// rust_engine/src/types/requests.rs
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::Deserializer;

pub mod archive;
pub mod comment;
pub mod media;
pub mod rec;
pub mod search;

use crate::types::enums::*; // Все ENUM-типы: ActionType, ReviewType, etc.
use crate::types::ids::*;
use crate::types::validators::*;

// ============================================================================
// === PUBLIC: Поиск и фильтрация =============================================
// ============================================================================
/// Внутренний запрос для поиска (после валидации)
#[derive(Debug, Clone, Deserialize)]
pub struct SearchReq {
    pub query: Option<String>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub tag: Option<String>,         // slug тега
    pub tag_ids: Option<Vec<TagId>>, // альтернатива по slug
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub radius_km: Option<f64>,
    pub channel_id: Option<ChannelId>,
    pub status: Option<Vec<EventStatus>>, // Строгий ENUM
    pub limit: u32,
    pub cursor: Option<String>,
    pub lang: Option<String>, // Для i18n fallback
}

// ============================================================================
// === PUBLIC: Рекомендации ===================================================
// ============================================================================

/// Запрос персонализированных рекомендаций
#[derive(Debug, Clone, Deserialize)]
pub struct RecReq {
    pub user_id: Option<UserId>,       // None → аноним, вернёт тренды
    pub channel_id: Option<ChannelId>, // Фильтр по каналу
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    #[serde(default = "default_limit")]
    pub limit: u32,
    #[serde(default)]
    pub skip_cache: bool, // Для отладки / принудительного пересчёта
}

#[inline]
fn default_limit() -> u32 {
    20
}

// ============================================================================
// === PUBLIC: Архив ==========================================================
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct GetArchiveReq {
    pub channel_id: Option<ChannelId>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    #[serde(default = "default_limit")]
    pub limit: u32,
    pub cursor: Option<String>,
}

// ============================================================================
// === PUBLIC: Социальное (комменты, отзывы, медиа) ===========================
// ============================================================================

/// Параметры для получения треда комментариев
#[derive(Debug, Clone, Deserialize)]
pub struct CommentParams {
    #[serde(default = "default_depth")]
    pub max_depth: u32,
    #[serde(default = "default_limit")]
    pub limit: u32,
    pub cursor: Option<String>,
}

#[inline]
fn default_depth() -> u32 {
    5
} // Защита от бесконечной рекурсии

/// Отзыв: pre/post оценка
#[derive(Debug, Clone, Deserialize)]
pub struct ReviewReq {
    event_id: EventId,
    #[serde(rename = "type")]
    pub review_type: ReviewType,
    #[serde(deserialize_with = "deserialize_rating_1_5")]
    pub rating: u8,
    pub text: Option<String>,
}

/// Параметры для выборки медиа
#[derive(Debug, Clone, Deserialize)]
pub struct MediaParams {
    pub media_type: Option<MediaType>, // image | video | audio
    #[serde(default = "default_limit")]
    pub limit: u32,
    pub cursor: Option<String>,
}

/// Реакция на медиа: лайк/дизлайк/репорт
#[derive(Debug, Clone, Deserialize)]
pub struct ReactReq {
    pub media_id: MediaId,
    pub user_id: UserId,
    pub reaction_type: MediaReaction, // Like | Dislike | Report
}

/// Логирование действия пользователя
#[derive(Debug, Clone, Deserialize)]
pub struct LogActionReq {
    pub event_id: EventId,
    pub channel_id: ChannelId,
    pub action: ActionType, // Строгий ENUM
    pub rating: Option<u8>,
}

// ============================================================================
// === AUTH: Пользовательские настройки =======================================
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct LocaleReq {
    #[serde(deserialize_with = "deserialize_bcp47")]
    pub language_code: String,
    #[serde(deserialize_with = "deserialize_iana_tz")]
    pub timezone_iana: String,
    #[serde(default, deserialize_with = "deserialize_iso4217_opt")]
    pub currency_code: Option<String>,
}

// ============================================================================
// === ADMIN: Модерация, OSINT, уведомления ===================================
// ============================================================================

/// Действие модератора
#[derive(Debug, Clone, Deserialize)]
pub struct ModerateReq {
    pub action: ModerationAction, // Approve | Reject | RequestChanges
    pub reason: Option<String>,
}

/// OSINT: добавить источник в очередь
#[derive(Debug, Clone, Deserialize)]
pub struct OsintReq {
    #[serde(deserialize_with = "deserialize_url")]
    pub source_url: String,
    #[serde(
        default = "default_priority",
        deserialize_with = "deserialize_priority_1_10"
    )]
    pub priority: u8,
}

#[inline]
fn default_priority() -> u8 {
    5
}

/// Планирование уведомления
#[derive(Debug, Clone, Deserialize)]
pub struct NotifyReq {
    pub user_id: Option<UserId>,
    pub ntype: NotificationType, // Строгий ENUM
    pub payload: serde_json::Value,
    pub at: DateTime<Utc>,
}

// ============================================================================
// === PUBLIC: Создание события ===============================================
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct CreateEventReq {
    pub channel_id: ChannelId,
    pub title: String,
    pub description: Option<String>,
    pub venue_id: Option<VenueId>,
    pub start_at: DateTime<Utc>,
    pub end_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub tag_ids: Option<Vec<TagId>>,
    pub cover_url: Option<String>,
    #[serde(default)]
    pub content_rating: ContentRating, // G, PG, PG13, R, NC17
}

// === Кастомные десериализаторы ===

fn deserialize_bcp47<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let code = String::deserialize(deserializer)?;
    validate_bcp47(&code).map_err(serde::de::Error::custom)?;
    Ok(code)
}

fn deserialize_iana_tz<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let tz = String::deserialize(deserializer)?;
    validate_iana_tz(&tz).map_err(serde::de::Error::custom)?;
    Ok(tz)
}

fn deserialize_iso4217_opt<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt: Option<String> = Option::deserialize(deserializer)?;
    match opt {
        Some(code) => {
            validate_iso4217(&code).map_err(serde::de::Error::custom)?;
            Ok(Some(code))
        }
        None => Ok(None),
    }
}

fn deserialize_rating_1_5<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    let val = u8::deserialize(deserializer)?;
    validate_rating_1_5(val).map_err(serde::de::Error::custom)?;
    Ok(val)
}

fn deserialize_priority_1_10<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    let val = u8::deserialize(deserializer)?;
    validate_priority_1_10(val).map_err(serde::de::Error::custom)?;
    Ok(val)
}

fn deserialize_url<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    validate_url(&s).map_err(serde::de::Error::custom)?;
    Ok(s)
}
