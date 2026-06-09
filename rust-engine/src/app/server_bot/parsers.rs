// rust_engine/src/app/server_bot/parsers.rs
use crate::app::app_error::AppError;
use crate::types::requests::{LocaleReq, SearchReq};
use crate::types::validators::*;

/// Парсинг callback "search:Москва:джаз:10"
pub fn parse_callback_search(payload: &str) -> Result<SearchReq, AppError> {
    let parts: Vec<&str> = payload.split(':').collect();
    if parts.len() < 2 {
        return Err(AppError::BadRequest("Invalid search format".into()));
    }

    let city = parts[1].to_string();
    if city.is_empty() {
        return Err(AppError::BadRequest("City required".into()));
    }

    let tag = parts
        .get(2)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let limit = parts
        .get(3)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(10);

    if limit > 100 {
        return Err(AppError::BadRequest("Limit too high".into()));
    }

    Ok(SearchReq {
        query: None,
        date_from: None,
        date_to: None,
        tag,
        tag_ids: None,
        lat: None,
        lon: None,
        radius_km: None,
        channel_id: None,
        status: None,
        limit,
        cursor: None,
        lang: None,
    })
}

/// Парсинг рейтинга: "5" → 5
pub fn parse_rating_input(text: &str) -> Result<u8, AppError> {
    let val = text
        .parse::<u8>()
        .map_err(|_| AppError::BadRequest("Rating must be 1-5".into()))?;
    validate_rating_1_5(val)?;
    Ok(val)
}
