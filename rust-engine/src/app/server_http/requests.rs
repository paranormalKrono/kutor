// rust_engine/src/server_http/requests.rs

use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::types::{ids::*, requests::*};

// ===== HTTP-адаптер =====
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
