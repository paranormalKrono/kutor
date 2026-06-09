// rust_engine/src/services/osint.rs
use crate::app::app_error::{AppError, AppResult};
use crate::app::cache::CacheManager;
use crate::db::{EventRepo, OsintRepo};
use crate::types::ids::{ChannelId, QueueId};
use crate::types::requests::*;
use crate::types::responses::{EventBrief, OsintQueueItem};
use crate::workers::types::ParsedEvent;

#[derive(Clone)]
pub struct OsintService {
    osint_repo: OsintRepo,
    event_repo: EventRepo,
    cache_manager: CacheManager,
    osint_channel_id: ChannelId,
}

impl OsintService {
    pub fn new(
        osint_repo: OsintRepo,
        event_repo: EventRepo,
        cache_manager: CacheManager,
        osint_channel_id: ChannelId,
    ) -> Self {
        Self {
            osint_repo,
            event_repo,
            cache_manager,
            osint_channel_id,
        }
    }

    pub async fn fetch_pending_tasks(&self, limit: i32) -> AppResult<Vec<OsintQueueItem>> {
        self.osint_repo.fetch_pending(limit).await
    }

    pub async fn mark_task_processed(&self, queue_id: QueueId) -> AppResult<()> {
        self.osint_repo.mark_processed(queue_id.into()).await
    }

    pub async fn mark_task_failed(&self, queue_id: QueueId, error: &str) -> AppResult<()> {
        self.osint_repo.mark_failed(queue_id.into(), error).await
    }

    /// Добавление URL в очередь
    pub async fn enqueue(&self, req: &OsintReq) -> AppResult<i64> {
        // Проверка на дубликат в очереди
        if self.osint_repo.exists_by_url(&req.source_url).await? {
            return Err(AppError::Conflict("Source already queued".into()));
        }
        self.osint_repo.enqueue(&req.source_url, req.priority).await
    }

    /// Обработка распарсенного события: проверки → создание → кэш
    pub async fn process_parsed_event(&self, parsed: ParsedEvent) -> AppResult<EventBrief> {
        // 1. Проверка на дубликат события
        if self
            .event_repo
            .exists_similar(self.osint_channel_id, &parsed.title, parsed.venue_id)
            .await?
        {
            return Err(AppError::Conflict("Similar event already exists".into()));
        }

        // 2. Создаём запрос
        let create_req = CreateEventReq {
            channel_id: self.osint_channel_id,
            title: parsed.title,
            description: parsed.description,
            venue_id: parsed.venue_id,
            start_at: parsed.start_at,
            end_at: parsed.end_at,
            tag_ids: parsed.tag_ids,
            cover_url: parsed.cover_url,
            content_rating: parsed.content_rating,
        };

        // 3. Создаём событие (внутри EventService будет инвалидация кэша)
        // Но для OSINT мы вызываем напрямую repo + кэш здесь, чтобы не дублировать логику
        let event_id = self
            .event_repo
            .create_with_schedule(
                create_req.channel_id,
                create_req.venue_id,
                &create_req.title,
                create_req.description.as_deref(),
                create_req.content_rating,
                create_req.cover_url.as_deref(),
                true, // is_osint = true
                create_req.start_at,
                create_req.end_at,
            )
            .await?;

        let brief = self
            .event_repo
            .get_brief(event_id)
            .await?
            .ok_or_else(|| AppError::Internal("Created event not found".into()))?;

        // 4. Инвалидация кэша
        self.cache_manager
            .invalidate_search_patterns(&SearchReq {
                channel_id: Some(self.osint_channel_id),
                ..Default::default()
            })
            .await;

        Ok(brief)
    }
}
