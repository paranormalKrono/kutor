// rust_engine/src/api/requests.rs
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer};
use sha2::{Digest, Sha256};
use std::str::FromStr;

use crate::types::enums::*; // Все ENUM-типы: ActionType, ReviewType, etc.
use crate::types::ids::*;

// ============================================================================
// === PUBLIC: Поиск и фильтрация =============================================
// ============================================================================

/// Фильтры из query-параметров: `GET /v1/events?city=...&tag=...`
#[derive(Debug, Clone, Deserialize)]
pub struct EventFilter {
    pub channel_id: Option<ChannelId>,
    #[serde(default)]
    pub tag_ids: Option<Vec<TagId>>,
    pub date_from: Option<DateTime<Utc>>,
    pub date_to: Option<DateTime<Utc>>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    #[serde(default)]
    pub radius_km: Option<f64>, // Только если заданы lat/lon
    #[serde(default)]
    pub limit: Option<u32>,
    pub cursor: Option<String>, // Для cursor-based pagination
}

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

impl From<EventFilter> for SearchReq {
    fn from(f: EventFilter) -> Self {
        Self {
            query: None,
            date_from: f.date_from,
            date_to: f.date_to,
            tag: None,
            tag_ids: f.tag_ids,
            lat: f.lat,
            lon: f.lon,
            radius_km: f.radius_km,
            channel_id: f.channel_id,
            status: None, // Задаётся отдельно, если нужно
            limit: f.limit.unwrap_or(20),
            cursor: f.cursor,
            lang: None,
        }
    }
}

impl SearchReq {
    /// Детерминированный ключ кэша (не зависит от порядка полей, без времени)
    pub fn cache_key(&self, prefix: &str) -> String {
        let mut hasher = Sha256::new();

        // Детерминированный порядок + нормализация
        hasher.update(self.query.as_deref().unwrap_or(""));
        hasher.update(
            self.date_from
                .map(|d| d.timestamp())
                .unwrap_or(0)
                .to_string(),
        );
        hasher.update(self.date_to.map(|d| d.timestamp()).unwrap_or(0).to_string());
        hasher.update(self.tag.as_deref().unwrap_or(""));
        hasher.update(format!("{:.4}", self.lat.unwrap_or(0.0))); // ~10м точность
        hasher.update(format!("{:.4}", self.lon.unwrap_or(0.0)));
        hasher.update(self.radius_km.unwrap_or(0.0).to_string());
        hasher.update(self.channel_id.map(|id| id.0).unwrap_or(0).to_string());
        hasher.update(self.limit.to_string());
        hasher.update(self.cursor.as_deref().unwrap_or(""));
        hasher.update(self.lang.as_deref().unwrap_or("ru"));

        format!("{}:{}", prefix, hex::encode(hasher.finalize()))
    }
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

impl RecReq {
    /// Ключ кэша с "корзиной" по времени (уменьшает дробление при частых запросах)
    pub fn cache_key(&self, prefix: &str) -> String {
        // Время в "корзинах" по 5 минут → меньше ключей, выше hit-rate
        let time_bucket = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            / 300; // 5 минут

        format!(
            "{}:{}:{}:{:.4}:{:.4}:{}:{}",
            prefix,
            self.user_id.map(|id| id.0).unwrap_or(0),
            self.channel_id.map(|id| id.0).unwrap_or(0),
            self.lat.unwrap_or(0.0),
            self.lon.unwrap_or(0.0),
            self.limit,
            time_bucket
        )
    }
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
    pub venue_id: Option<i64>,
    pub start_at: DateTime<Utc>,
    pub end_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub tag_ids: Option<Vec<TagId>>,
    pub cover_url: Option<String>,
    #[serde(default)]
    pub content_rating: ContentRating, // G, PG, PG13, R, NC17
}

// ============================================================================
// === Утилиты ================================================================
// ============================================================================

// === Числовые диапазоны ===
fn deserialize_rating_1_5<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    let val = u8::deserialize(deserializer)?;
    if (1..=5).contains(&val) {
        Ok(val)
    } else {
        Err(serde::de::Error::custom(format!(
            "Rating must be 1-5, got {}",
            val
        )))
    }
}

fn deserialize_priority_1_10<'de, D>(deserializer: D) -> Result<u8, D::Error>
where
    D: Deserializer<'de>,
{
    let val = u8::deserialize(deserializer)?;
    if (1..=10).contains(&val) {
        Ok(val)
    } else {
        Err(serde::de::Error::custom(format!(
            "Priority must be 1-10, got {}",
            val
        )))
    }
}

// === Строковые форматы ===
fn deserialize_bcp47<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if unic_langid::LanguageIdentifier::from_str(&s).is_ok() {
        Ok(s.to_lowercase())
    } else {
        Err(serde::de::Error::custom(format!(
            "Invalid BCP-47 language code: {}",
            s
        )))
    }
}

fn deserialize_iana_tz<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if chrono_tz::Tz::from_str(&s).is_ok() {
        Ok(s)
    } else {
        Err(serde::de::Error::custom(format!(
            "Invalid IANA timezone: {}",
            s
        )))
    }
}

fn deserialize_iso4217_opt<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    match opt {
        Some(c) if iso4217::alpha3(&c.to_uppercase()).is_some() => Ok(Some(c.to_uppercase())),
        Some(c) => Err(serde::de::Error::custom(format!("Invalid ISO 4217: {}", c))),
        None => Ok(None),
    }
}

fn deserialize_url<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if url::Url::parse(&s).is_ok() {
        Ok(s)
    } else {
        Err(serde::de::Error::custom(format!("Invalid URL: {}", s)))
    }
}
