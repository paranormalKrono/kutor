use chrono::{DateTime, Utc};

use crate::types::{
    enums::ContentRating,
    ids::{TagId, VenueId},
};

/// Промежуточный результат парсинга (ещё не валидирован)
#[derive(Debug, Clone)]
pub struct ParsedEvent {
    pub title: String,
    pub description: Option<String>,
    pub venue_id: Option<VenueId>,
    pub start_at: DateTime<Utc>,
    pub end_at: Option<DateTime<Utc>>,
    pub tag_ids: Option<Vec<TagId>>,
    pub cover_url: Option<String>,
    pub content_rating: ContentRating,
    pub source_url: String, // для логов / дебага
}
