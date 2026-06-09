// src/db/moderation.rs
use crate::app::app_error::AppResult;
use crate::types::enums::{EntityType, ModerationAction};
use crate::types::ids::UserId;
use crate::types::responses::ModerationItem;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct ModerationRepo {
    pub pool: PgPool,
}

impl ModerationRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn get_queue(&self, _limit: i32) -> AppResult<Vec<ModerationItem>> {
        // queries/users_moderation_osint.sql -> get_moderation_queue
        todo!("SELECT ... FROM comments UNION ALL SELECT ... FROM events WHERE status = 'pending' LIMIT $1");
    }

    #[instrument(skip(self))]
    pub async fn apply(
        &self,
        _entity_type: EntityType,
        _entity_id: i64,
        _action: &ModerationAction,
        _moderator_id: UserId,
        _reason: Option<&str>,
    ) -> AppResult<()> {
        // queries/users_moderation_osint.sql -> apply_moderation_decision
        todo!("BEGIN; INSERT INTO moderation_logs ...; UPDATE [table] SET moderation_status = $1 ...; COMMIT;");
    }
}
