// rust_engine/src/services/social.rs
use crate::app::app_error::{AppError, AppResult};
use crate::db::SocialRepo;
use crate::types::ids::*;
use crate::types::requests::*;
use crate::types::responses::*;

#[derive(Clone)]
pub struct SocialService {
    repo: SocialRepo,
}

impl SocialService {
    pub fn new(repo: SocialRepo) -> Self {
        Self { repo }
    }

    /// Тред: EventId + CommentParams → CommentThreadResp
    pub async fn get_thread(
        &self,
        event_id: EventId,
        params: &CommentParams,
    ) -> AppResult<CommentThreadResp> {
        // TODO: repo.get_thread_comments(event_id, params)
        // - Рекурсивный CTE, защита от циклов, пагинация
        todo!()
    }

    /// Отзыв: EventId + ReviewReq → ()
    pub async fn submit_review(&self, event_id: EventId, req: &ReviewReq) -> AppResult<()> {
        // TODO: repo.submit_review(event_id, req)
        // - Обновить агрегированный рейтинг события
        todo!()
    }

    /// Лог: LogActionReq → ()
    pub async fn log_action(&self, req: &LogActionReq) -> AppResult<()> {
        // TODO: repo.log_user_action(req)
        // - Асинхронная запись, не блокировать ответ
        todo!()
    }
}
