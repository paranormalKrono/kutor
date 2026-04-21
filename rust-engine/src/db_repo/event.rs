use sqlx::PgPool;
use tracing::instrument;

use crate::app::AppResult;
use crate::types::ids::{EventId, TagId, UserId};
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

    #[instrument(skip(self))]
    pub async fn get_by_id(&self, event_id: EventId) -> AppResult<EventBrief> {
        // queries/events_core.sql -> get_event_full_details
        todo!("sqlx::query_file_as!(EventBrief, \"queries/events_core.sql\", \"get_event_full_details\", event_id.0)");
    }

    #[instrument(skip(self))]
    pub async fn get_archive(&self, req: &GetArchiveReq) -> AppResult<SearchResp> {
        todo!()
    }

    #[instrument(skip(self))]
    pub async fn get_trending(&self, city: Option<&str>, limit: i32) -> AppResult<SearchResp> {
        todo!()
    }

    #[instrument(skip(self))]
    pub async fn create_with_check(
        &self,
        user_id: UserId,
        req: &CreateEventReq,
    ) -> AppResult<EventBrief> {
        // Внутри: INSERT → сразу сделать SELECT для возврата полного EventBrief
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
}
