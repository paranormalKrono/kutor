// src/db/notification.rs
use crate::app::app_error::AppResult;
use crate::types::ids::{ChannelId, UserId};
use crate::types::requests::RecReq;
use crate::types::responses::EventBrief;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct RecommendationRepo {
    pub pool: PgPool,
}

impl RecommendationRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn get_for_user(
        &self,
        _user_id: UserId,
        _req: &RecReq,
    ) -> AppResult<Vec<EventBrief>> {
        // queries/recommendations_scoring.sql -> get_candidate_events + Rust скоринг
        todo!("Получить кандидатов через SQL, применить веса в Rust, отсортировать, вернуть топ");
    }

    #[instrument(skip(self))]
    pub async fn get_trending(&self, _limit: u32) -> AppResult<Vec<EventBrief>> {
        // queries/recommendations_scoring.sql -> get_trending_fallback
        todo!("sqlx::query_file_as!(EventBrief, \"queries/recommendations_scoring.sql\", \"get_trending_fallback\", \"attended\", limit)");
    }

    #[instrument(skip(self))]
    pub async fn get_channel_reputation(&self, _channel_id: ChannelId) -> AppResult<f64> {
        // queries/recommendations_scoring.sql -> get_channel_reputation_signals
        todo!("SELECT engagement_rate ... WHERE channel_id = $1");
    }
}
