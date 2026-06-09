// rust_engine/src/services/notification.rs
use crate::app::app_error::{AppError, AppResult};
use crate::app::cache::CacheManager;
use crate::db::NotificationRepo;
use crate::types::{ids::*, requests::*, responses::*};
use chrono::{DateTime, Utc};
use std::sync::Arc;

#[derive(Clone)]
pub struct NotificationService {
    repo: NotificationRepo,
    cache_manager: CacheManager,
}

impl NotificationService {
    pub fn new(repo: NotificationRepo, cache_manager: CacheManager) -> Self {
        Self {
            repo,
            cache_manager,
        }
    }

    /// Планирование: NotifyReq → ScheduledResp
    pub async fn schedule(&self, req: &NotifyReq) -> AppResult<ScheduledResp> {
        // TODO:
        // 1. Валидация payload по ntype
        // 2. repo.schedule_notification(req)
        // 3. Добавление в Redis sorted set для воркера
        todo!()
    }
}
