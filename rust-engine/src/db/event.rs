use chrono::{DateTime, Utc};
// src/db/event.rs
use pgvector::Vector;
use sqlx::PgPool;
use tracing::instrument;

use crate::app::app_error::AppResult;
use crate::types::enums::ContentRating;
use crate::types::ids::{ChannelId, EventId, TagId, UserId, VenueId};
use crate::types::requests::{CreateEventReq, GetArchiveReq, SearchReq};
use crate::types::responses::{EventBrief, SearchResp};

#[derive(Clone)]
pub struct EventRepo {
    pub pool: PgPool,
}

impl EventRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn search(&self, req: &SearchReq) -> AppResult<SearchResp> {
        // Внутри: собрать SearchResp { items, next_cursor }
        todo!()
    }

    /// Получает EventBrief по ID
    #[instrument(skip(self))]
    pub async fn get_by_id(&self, event_id: EventId) -> AppResult<Option<EventBrief>> {
        let brief = sqlx::query_as!(EventBrief, "get_event_by_id", event_id.0)
            .fetch_optional(&self.pool)
            .await?;
        Ok(brief)
    }

    #[instrument(skip(self))]
    pub async fn get_archived_events(&self, req: &GetArchiveReq) -> AppResult<SearchResp> {
        todo!()
    }

    #[instrument(skip(self))]
    pub async fn get_trending_events(
        &self,
        city: Option<&str>,
        limit: i32,
    ) -> AppResult<SearchResp> {
        todo!()
    }

    #[instrument(skip(self))]
    pub async fn attach_tag(&self, _event_id: EventId, _tag_id: TagId) -> AppResult<()> {
        todo!("INSERT INTO eventstags (event_id, tag_id) VALUES ($1, $2) ON CONFLICT DO NOTHING");
    }

    #[instrument(skip(self))]
    pub async fn sync_prices(&self, _event_id: EventId) -> AppResult<()> {
        // queries/events_core.sql -> sync_event_ticket_prices
        todo!("EXECUTE sync_event_ticket_prices($1)");
    }

    #[instrument(skip(self))]
    pub async fn get_vector(&self, _event_id: EventId) -> AppResult<Vector> {
        todo!("SELECT vector FROM events WHERE id = $1 AND status = 'active'");
    }

    #[instrument(skip(self))]
    pub async fn create_with_schedule(
        &self,
        channel_id: ChannelId,
        venue_id: Option<VenueId>,
        title: &str,
        description: Option<&str>,
        content_rating: ContentRating,
        cover_url: Option<&str>,
        is_osint: bool,
        start_at: DateTime<Utc>,
        end_at: Option<DateTime<Utc>>,
    ) -> AppResult<EventId> {
        let vector_zeros = vec![0.0_f32; 32];
        let moderation = if is_osint { "auto_approved" } else { "pending" };

        let event_id = sqlx::query_scalar!(
            "create_event_with_schedule",
            channel_id.0,
            venue_id.map(|v| v.0),
            title.trim(),
            description,
            content_rating.to_string(),
            "published" as String,
            moderation,
            cover_url,
            is_osint,
            vector_zeros,
            start_at,
            end_at
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(EventId(event_id))
    }

    #[instrument(skip(self))]
    pub async fn get_brief(&self, event_id: EventId) -> AppResult<Option<EventBrief>> {
        let brief = sqlx::query_as!(EventBrief, "get_event_brief_with_schedule", event_id.0)
            .fetch_optional(&self.pool)
            .await?;
        Ok(brief)
    }

    #[instrument(skip(self))]
    pub async fn exists_similar(
        &self,
        channel_id: ChannelId,
        title: &str,
        venue_id: Option<VenueId>,
    ) -> AppResult<bool> {
        let pattern = format!("%{}%", title.trim());
        let exists =
            sqlx::query_scalar!("check_event_duplicate", channel_id.0, pattern, venue_id.0)
                .fetch_one(&self.pool)
                .await?;
        Ok(exists)
    }
}
