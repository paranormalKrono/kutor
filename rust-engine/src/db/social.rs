// src/db/social.rs
use crate::app::app_error::AppResult;
use crate::types::ids::EventId;
use crate::types::requests::{CommentParams, LogActionReq, ReviewReq};
use crate::types::responses::CommentThreadResp;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct SocialRepo {
    pub pool: PgPool,
}

impl SocialRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn get_thread(
        &self,
        event_id: EventId,
        params: &CommentParams,
    ) -> AppResult<CommentThreadResp> {
        // Внутри: собрать CommentThreadResp { event_id, comments, next_cursor }
        todo!()
    }

    #[instrument(skip(self))]
    pub async fn submit_review(&self, _event_id: EventId, _req: &ReviewReq) -> AppResult<()> {
        // queries/social_content.sql -> submit_review_with_context + update_user_event_rating
        todo!("BEGIN; INSERT INTO reviews ...; INSERT INTO user_event_log ...; COMMIT;");
    }

    #[instrument(skip(self))]
    pub async fn log_action(&self, _req: &LogActionReq) -> AppResult<()> {
        // queries/users_moderation_osint.sql -> log_user_action_atomic (вызов функции)
        todo!("SELECT log_user_action($1, $2, $3, $4, $5)");
    }
}
