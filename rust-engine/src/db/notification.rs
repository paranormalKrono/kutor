// src/db/notification.rs
use crate::types::enums::NotificationType;
use crate::types::ids::UserId;
use crate::{app::app_error::AppResult, types::responses::ScheduledResp};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct NotificationRepo {
    pub pool: PgPool,
}
impl NotificationRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
    #[instrument(skip(self))]
    pub async fn schedule(
        &self,
        _user_id: Option<UserId>,
        _type: &NotificationType,
        _payload: &Value,
        _at: DateTime<Utc>,
    ) -> AppResult<ScheduledResp> {
        // queries/users_moderation_osint.sql -> schedule_notification_batch
        todo!("INSERT INTO notifications (user_id, type, payload, scheduled_at) VALUES (...) RETURNING notif_id");
    }
}
