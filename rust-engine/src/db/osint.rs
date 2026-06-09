// src/db/osint.rs
use crate::{app::app_error::AppResult, types::ids::QueueId};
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
    pub async fn enqueue(&self, url: &str, priority: u8) -> AppResult<i64> {
        let id = sqlx::query_scalar!("enqueue_osint_item", url, json!({}), priority as i32)
            .fetch_one(&self.pool)
            .await?;
        Ok(id)
    }

    #[instrument(skip(self))]
    pub async fn fetch_pending(&self, limit: i32) -> AppResult<Vec<OsintQueueItem>> {
        let items = sqlx::query_as!(OsintQueueItem, "fetch_osint_pending", limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(items)
    }

    #[instrument(skip(self))]
    pub async fn mark_processed(&self, queue_id: i64) -> AppResult<()> {
        sqlx::query!("mark_osint_processed", queue_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn mark_failed(&self, queue_id: i64, error: &str) -> AppResult<()> {
        sqlx::query!("mark_osint_failed", queue_id, error)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    #[instrument(skip(self))]
    pub async fn exists_by_url(&self, url: &str) -> AppResult<bool> {
        let exists = sqlx::query_scalar!("check_osint_duplicate", url)
            .fetch_one(&self.pool)
            .await?;
        Ok(exists)
    }
}
