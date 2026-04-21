use crate::app::AppResult;
use crate::types::ids::UserId;
use crate::types::requests::RecReq;
use crate::types::responses::RecResp;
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
    pub async fn get_for_user(&self, _user_id: UserId, _req: &RecReq) -> AppResult<Vec<RecResp>> {
        // queries/recommendations_scoring.sql -> get_candidate_events + Rust скоринг
        todo!("Получить кандидатов через SQL, применить веса в Rust, отсортировать, вернуть топ");
    }

    #[instrument(skip(self))]
    pub async fn get_trending(&self, _limit: u32) -> AppResult<Vec<RecResp>> {
        // queries/recommendations_scoring.sql -> get_trending_fallback
        todo!("sqlx::query_file_as!(RecResp, \"queries/recommendations_scoring.sql\", \"get_trending_fallback\", \"attended\", limit)");
    }

    #[instrument(skip(self))]
    pub async fn get_channel_reputation(&self, _channel_id: i64) -> AppResult<f64> {
        // queries/recommendations_scoring.sql -> get_channel_reputation_signals
        todo!("SELECT engagement_rate ... WHERE channel_id = $1");
    }
}
