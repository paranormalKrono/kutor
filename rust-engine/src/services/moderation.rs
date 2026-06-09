// rust_engine/src/services/moderation.rs
use crate::app::app_error::{AppError, AppResult};
use crate::db::ModerationRepo;
use crate::types::enums::ModerationAction;
use crate::types::{enums::EntityType, ids::*, requests::*, responses::*};

#[derive(Clone)]
pub struct ModerationService {
    repo: ModerationRepo,
}

impl ModerationService {
    pub fn new(repo: ModerationRepo) -> Self {
        Self { repo }
    }

    /// Очередь: limit → Vec<ModerationItem>
    pub async fn get_queue(&self, limit: i32) -> AppResult<Vec<ModerationItem>> {
        // TODO: repo.get_moderation_queue(limit)
        todo!()
    }

    /// Решение: EntityType + id + ModerateReq + UserId → ()
    pub async fn apply(
        &self,
        entity_type: EntityType,
        entity_id: i64,
        action: &ModerationAction,
        moderator_id: UserId,
        reason: Option<&str>,
    ) -> AppResult<()> {
        // TODO: repo.apply_moderation(entity_type, entity_id, action, moderator_id, reason)
        todo!()
    }
}
