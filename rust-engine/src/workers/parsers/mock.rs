use crate::workers::parsers::EventParser;
// rust_engine/src/parsers/osint/mock.rs
use crate::types::enums::ContentRating;
use crate::{app::app_error::AppResult, workers::types::ParsedEvent};
use chrono::{Duration, Utc};

pub struct MockParser;

#[async_trait::async_trait]
impl EventParser for MockParser {
    fn supports(&self, _url: &str) -> bool {
        true
    }

    async fn parse(&self, url: &str) -> AppResult<ParsedEvent> {
        // Имитируем задержку сети
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        Ok(ParsedEvent {
            title: format!("🎭 Event from {}", url),
            description: Some("Auto-imported via OSINT".into()),
            venue_id: None,
            start_at: Utc::now() + Duration::days(3),
            end_at: None,
            tag_ids: None,
            cover_url: None,
            content_rating: ContentRating::default(), // G
            source_url: url.to_string(),
        })
    }
}
