// src/db/prototype.rs
use crate::app::app_error::AppResult;
use pgvector::Vector;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct PrototypeRepo {
    pub pool: PgPool,
}
impl PrototypeRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    #[instrument(skip(self))]
    pub async fn get_all(&self) -> AppResult<Vector> {
        todo!("SELECT vector FROM prototypes");
    }
}
