// src/db/media.rs
use crate::app::app_error::AppResult;
use crate::types::enums::{EntityType, MediaReaction};
use crate::types::ids::{EventId, MediaId, UserId};
use crate::types::requests::MediaParams;
use crate::types::responses::MediaGalleryResp;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct MediaRepo {
    pub pool: PgPool,
}

impl MediaRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn get_by_entity(
        &self,
        entity_type: EntityType,
        entity_id: EventId,
        params: &MediaParams,
    ) -> AppResult<MediaGalleryResp> {
        // Внутри: собрать MediaGalleryResp { event_id, items, next_cursor }
        todo!()
    }

    // Правильная сигнатура:
    pub async fn react(
        &self,
        _media_id: MediaId,
        _user_id: UserId,         // Добавляем явно, не из запроса
        _reaction: MediaReaction, // Строгий enum, не строка
    ) -> AppResult<()> {
        // queries/social_content.sql -> upsert_media_reaction + recalculate_media_score
        todo!("INSERT INTO media_reactions ... ON CONFLICT DO UPDATE; UPDATE media_assets SET reaction_score = ...");
    }
}
