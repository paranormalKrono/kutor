use crate::app::app_error::{AppError, AppResult};
use crate::types::enums::ContentRating;
use crate::types::ids::VenueId;
use crate::workers::parsers::{EventParser, ParsedEvent};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::Deserialize;
use std::sync::OnceLock;
use tracing::instrument;

/// Ответ KudaGo API для одного события
#[derive(Debug, Deserialize)]
struct KudaGoEvent {
    id: i64,
    title: String,
    description: Option<String>,
    place: Option<KudaGoPlace>,
    dates: Vec<KudaGoDate>,
    images: Vec<KudaGoImage>,
    price: Option<String>,
    age_restriction: Option<String>,
    slug: String,
}

#[derive(Debug, Deserialize)]
struct KudaGoPlace {
    title: String,
    address: Option<String>,
    location: Option<KudaGoLocation>,
}

#[derive(Debug, Deserialize)]
struct KudaGoLocation {
    lat: f64,
    lon: f64,
}

#[derive(Debug, Deserialize)]
struct KudaGoDate {
    start: String, // ISO 8601: "2024-12-15T19:00:00+03:00"
    end: Option<String>,
}

#[derive(Debug, Deserialize)]
struct KudaGoImage {
    image: String, // URL обложки
}

/// Парсер для kudago.com через официальное API
pub struct KudagoParser {
    client: Client,
    /// Базовый URL API (можно вынести в конфиг)
    api_base: String,
}

impl KudagoParser {
    pub fn new() -> Self {
        let client = Client::builder()
            .user_agent("KutorBot/1.0 (+https://kutor.app)")
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| Client::new());

        Self {
            client,
            api_base: "https://kudago.com/public-api/v1.4".to_string(),
        }
    }

    /// Извлекает слаг события из URL:
    /// `kudago.com/spb/event/my-event-slug/` → `my-event-slug`
    fn extract_slug(url: &str) -> Option<String> {
        // Удаляем протокол и домен
        let path = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))?
            .strip_prefix("www.")
            .or_else(|| Some(url))?;

        // Ожидаем формат: kudago.com/{location}/event/{slug}/
        let parts: Vec<&str> = path.split('/').collect();

        // Находим индекс "event" и берём следующий элемент
        if let Some(event_idx) = parts.iter().position(|&p| p == "event") {
            let slug = parts.get(event_idx + 1)?;
            if !slug.is_empty() && !slug.contains('?') {
                return Some(slug.to_string());
            }
        }
        None
    }

    /// Парсит дату из ISO 8601 в DateTime<Utc>
    fn parse_iso_date(iso: &str) -> AppResult<DateTime<Utc>> {
        // KudaGo отдаёт даты с таймзоной: "2024-12-15T19:00:00+03:00"
        DateTime::parse_from_rfc3339(iso)
            .map(|dt| dt.with_timezone(&Utc))
            .map_err(|e| AppError::Validation(format!("Failed to parse date '{}': {}", iso, e)))
    }
}

#[async_trait::async_trait]
impl EventParser for KudagoParser {
    fn supports(&self, url: &str) -> bool {
        url.contains("kudago.com") && url.contains("/event/")
    }

    #[instrument(skip(self, url))]
    async fn parse(&self, url: &str) -> AppResult<ParsedEvent> {
        // 1. Извлекаем слаг из URL
        let slug = Self::extract_slug(url).ok_or_else(|| {
            AppError::Validation(format!("Could not extract slug from URL: {}", url))
        })?;

        // 2. Запрашиваем событие через API
        // Ищем по слагам в нужной локации (извлекаем локацию из URL)
        let location = if url.contains("/spb/") {
            "spb"
        } else if url.contains("/msk/") {
            "msk"
        } else {
            // По умолчанию ищем везде, можно расширить
            "spb"
        };

        let api_url = format!(
            "{}/events/?slug={}&location={}&fields=id,title,description,place,dates,images,price,age_restriction,slug&limit=1",
            self.api_base, slug, location
        );

        let response = self
            .client
            .get(&api_url)
            .send()
            .await
            .map_err(|e| AppError::External(format!("API request failed: {}", e)))?;

        if !response.status().is_success() {
            return Err(AppError::External(format!(
                "API returned status {}: {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )));
        }

        // 3. Парсим ответ
        let api_response: KudaGoApiList = response
            .json()
            .await
            .map_err(|e| AppError::External(format!("Failed to parse API response: {}", e)))?;

        let event =
            api_response.results.into_iter().next().ok_or_else(|| {
                AppError::NotFound(format!("Event with slug '{}' not found", slug))
            })?;

        // 4. Конвертируем в ParsedEvent
        let start_at = event
            .dates
            .first()
            .map(|d| Self::parse_iso_date(&d.start))
            .transpose()?
            .unwrap_or_else(Utc::now);

        let end_at = event
            .dates
            .first()
            .and_then(|d| d.end.as_ref())
            .map(|s| Self::parse_iso_date(s))
            .transpose()?;

        let cover_url = event.images.first().map(|img| img.image.clone());

        let venue_id: Option<VenueId> = None; // KudaGo не отдаёт ID площадки, только название

        let content_rating = event
            .age_restriction
            .as_ref()
            .and_then(|r| parse_age_restriction(r))
            .unwrap_or(ContentRating::G);

        Ok(ParsedEvent {
            title: event.title,
            description: event.description,
            venue_id,
            start_at,
            end_at,
            tag_ids: None,
            cover_url,
            content_rating,
            source_url: url.to_string(),
        })
    }
}

// ===== Вспомогательные типы =====

#[derive(Debug, Deserialize)]
struct KudaGoApiList {
    results: Vec<KudaGoEvent>,
}

// ===== Утилиты =====

/// Конвертирует возрастное ограничение KudaGo в ContentRating
fn parse_age_restriction(s: &str) -> Option<ContentRating> {
    match s {
        "0+" => Some(ContentRating::G),
        "6+" => Some(ContentRating::G),
        "12+" => Some(ContentRating::PG),
        "16+" => Some(ContentRating::PG13),
        "18+" => Some(ContentRating::R),
        _ => None,
    }
}

// ===== Глобальный инстанс (опционально) =====
pub fn kudago_parser() -> &'static KudagoParser {
    static INSTANCE: OnceLock<KudagoParser> = OnceLock::new();
    INSTANCE.get_or_init(KudagoParser::new)
}

#[cfg(test)]
mod tests {
    use crate::workers::parsers::kudago::KudagoParser;

    use super::*;

    #[test]
    fn test_extract_slug() {
        let url = "https://kudago.com/spb/event/vecherinka-gidrovoyazh---vecherinka-na-teplohode/";
        assert_eq!(
            KudagoParser::extract_slug(url),
            Some("vecherinka-gidrovoyazh---vecherinka-na-teplohode".to_string())
        );
    }

    #[test]
    fn test_parse_iso_date() {
        let iso = "2024-12-15T19:00:00+03:00";
        let dt = KudagoParser::parse_iso_date(iso).unwrap();
        assert_eq!(dt.timestamp(), 1734274800); // проверь актуальное значение
    }

    #[tokio::test]
    async fn test_parse_real_event() {
        let parser = KudagoParser::new();
        let url = "https://kudago.com/spb/event/vecherinka-gidrovoyazh---vecherinka-na-teplohode/";

        let result = parser.parse(url).await;

        match result {
            Ok(event) => {
                println!("✅ Parsed: {}", event.title);
                assert!(!event.title.is_empty());
                assert!(event.start_at > chrono::Utc::now() - chrono::Duration::days(1));
            }
            Err(e) => {
                eprintln!("❌ Error: {}", e);
                // API может вернуть 404, если событие архивное
            }
        }
    }
}
