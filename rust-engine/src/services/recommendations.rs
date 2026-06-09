// rust_engine/src/services/recommendations.rs
use crate::app::app_error::{AppError, AppResult};
use crate::app::cache::CacheManager;
use crate::db::{PrototypeRepo, RecommendationRepo};
use crate::types::ids::*;
use crate::types::requests::*;
use crate::types::responses::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct RecommendationService {
    repo: RecommendationRepo,
    prototype_repo: PrototypeRepo,
    cache_manager: CacheManager,
}

impl RecommendationService {
    pub fn new(
        repo: RecommendationRepo,
        prototype_repo: PrototypeRepo,
        cache_manager: CacheManager,
    ) -> Self {
        Self {
            repo,
            prototype_repo,
            cache_manager,
        }
    }

    pub async fn get_trending(&self, req: &RecReq) -> AppResult<Vec<EventBrief>> {
        todo!()
    }

    /// Персонализация: UserId + RecReq → Vec<EventBrief>
    pub async fn get_for_user(&self, req: &RecReq) -> AppResult<Vec<EventBrief>> {
        // TODO:
        // 1. Кэш: если !req.skip_cache, проверить Redis по req.cache_key()
        // 2. Загрузить user_vector, если пустой → тренды
        // 3. Скоринг кандидатов (Hopfield/Attention)
        // 4. Format as Vec<EventBrief>, сохранить в кэш
        todo!()
    }
}
