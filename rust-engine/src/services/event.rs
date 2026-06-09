// rust_engine/src/services/event.rs

use crate::app::app_error::AppError;
use crate::app::app_error::AppResult;
use crate::app::cache::CacheManager;
use crate::db::EventRepo;
use crate::types::ids::*;
use crate::types::requests::*;
use crate::types::responses::*;

#[derive(Clone)]
pub struct EventService {
    repo: EventRepo,
    cache_manager: CacheManager,
}

impl EventService {
    pub fn new(repo: EventRepo, cache_manager: CacheManager) -> Self {
        Self {
            repo,
            cache_manager,
        }
    }

    /// Поиск: SearchReq → SearchResp
    pub async fn search(&self, req: &SearchReq) -> AppResult<SearchResp> {
        // TODO: repo.search_events(req)
        // - Применить фильтры из req (date, tag, geo, channel, status)
        // - Cursor-based pagination
        // - Вернуть SearchResp { items, next_cursor }
        todo!()
    }

    /// Детали события: EventId → EventBrief
    pub async fn get_by_id(&self, event_id: EventId) -> AppResult<EventBrief> {
        // TODO: repo.get_event_by_id(event_id)
        // - JOIN с каналами для channel_name
        // - NotFound если не найдено
        todo!()
    }

    /// Архив: GetArchiveReq → SearchResp
    pub async fn get_archive(&self, req: &GetArchiveReq) -> AppResult<SearchResp> {
        // TODO: repo.get_archive(req)
        // - WHERE status='archived' OR start_at < NOW()
        // - Те же фильтры, что и search, но для прошедших
        todo!()
    }

    /// Тренды: город + лимит → SearchResp
    pub async fn get_trending(&self, city: Option<&str>, limit: i32) -> AppResult<SearchResp> {
        // 1. Попытка взять из кэша
        let cache_key = format!("trending:{}", city.unwrap_or("global"));

        let items = self
            .cache_manager
            .cached(&cache_key, 300, || async {
                // 2. Если кэш промах — идём в репозиторий
                self.repo.get_trending_events(city, limit).await
            })
            .await?;

        Ok(items)
    }

    /// Создание события: проверки → БД → кэш
    pub async fn create(&self, req: &CreateEventReq, is_osint: bool) -> AppResult<EventBrief> {
        // 1. Проверка на дубликат (только для не-OSINT)
        if !is_osint {
            if self
                .repo
                .exists_similar(req.channel_id, &req.title, req.venue_id)
                .await?
            {
                return Err(AppError::Conflict("Similar event already exists".into()));
            }
        }

        // 2. Создание в БД
        let event_id = self
            .repo
            .create_with_schedule(
                req.channel_id,
                req.venue_id,
                &req.title,
                req.description.as_deref(),
                req.content_rating.clone(),
                req.cover_url.as_deref(),
                is_osint,
                req.start_at,
                req.end_at,
            )
            .await?;

        // 3. Получаем готовый EventBrief
        let brief = self
            .repo
            .get_brief(event_id)
            .await?
            .ok_or_else(|| AppError::Internal("Created event not found".into()))?;

        // 4. Инвалидация кэша (тренды, поиск)
        self.cache_manager
            .invalidate_search_patterns(&SearchReq {
                channel_id: Some(req.channel_id),
                ..Default::default()
            })
            .await;

        Ok(brief)
    }
}
