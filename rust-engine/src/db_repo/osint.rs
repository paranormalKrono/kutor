// src/repos/osint.rs
use crate::app::AppResult;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct OsintRepo {
    pub pool: PgPool,
}
impl OsintRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    #[instrument(skip(self))]
    pub async fn enqueue(&self, _url: &str, _priority: u8) -> AppResult<()> {
        // queries/users_moderation_osint.sql -> enqueue_osint_item
        todo!("INSERT INTO osintqueue (source_url, raw_data, status, priority) VALUES (...) ON CONFLICT DO NOTHING");
    }
}
