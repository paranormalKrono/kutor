// rust_engine/src/services/media.rs
use crate::app::app_error::{AppError, AppResult};
use crate::db::MediaRepo;
use crate::types::{enums::EntityType, ids::*, requests::*, responses::*};

#[derive(Clone)]
pub struct MediaService {
    repo: MediaRepo,
}

impl MediaService {
    pub fn new(repo: MediaRepo) -> Self {
        Self { repo }
    }

    /// Галерея: EntityType + id + MediaParams → MediaGalleryResp
    pub async fn get_by_entity(
        &self,
        entity_type: EntityType,
        entity_id: EventId,
        params: &MediaParams,
    ) -> AppResult<MediaGalleryResp> {
        // TODO: repo.get_media_by_entity(entity_type, entity_id, params)
        todo!()
    }

    /// Реакция: MediaId + ReactReq → ()
    pub async fn react(&self, req: &ReactReq) -> AppResult<()> {
        // TODO: repo.react_to_media(media_id, req)
        todo!()
    }
}
