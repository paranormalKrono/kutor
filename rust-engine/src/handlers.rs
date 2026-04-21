// rust_engine/src/api/handlers.rs
use axum::{
    extract::{Path, Query, State},
    Json,
};
use redis::AsyncCommands;
use tracing::instrument;

use crate::{
    app::{AppError, AppResult},
    types::{enums::EntityType, ids::*, requests::*, responses::*},
    utils::cached,
    AppState,
};

// ============================================================================
// === PUBLIC HANDLERS (без авторизации) ======================================
// ============================================================================

/// `GET /v1/events?city=...&tag=...&cursor=...`
#[instrument(skip(app))]
pub async fn list_events(
    State(app): State<AppState>,
    Query(filter): Query<EventFilter>,
) -> AppResult<Json<SearchResp>> {
    let req = SearchReq::from(filter);
    let key = crate::cache_key!("events:list", req);

    // cached() теперь работает напрямую с SearchResp из репо
    cached(&app, &key, 300, || async {
        app.repo.event.search(&req).await // ← Возвращает SearchResp
    })
    .await
    .map(Json)
}

/// `GET /v1/events/{id}`
#[instrument(skip(app))]
pub async fn get_event(
    State(app): State<AppState>,
    Path(event_id): Path<EventId>,
) -> AppResult<Json<EventBrief>> {
    let key = format!("event:detail:{}", event_id.0);

    cached(&app, &key, 600, || async {
        app.repo.event.get_by_id(event_id).await // ← Возвращает EventBrief
    })
    .await
    .map(Json)
}

/// `GET /v1/archive?cursor=...`
#[instrument(skip(app))]
pub async fn get_archive(
    State(app): State<AppState>,
    Query(req): Query<GetArchiveReq>,
) -> AppResult<Json<SearchResp>> {
    // Репозиторий сам формирует SearchResp с пагинацией
    app.repo.event.get_archive(&req).await.map(Json)
}

/// `POST /v1/recommendations`
#[instrument(skip(app))]
pub async fn get_recommendations(
    State(app): State<AppState>,
    Json(req): Json<RecReq>,
) -> AppResult<Json<Vec<RecResp>>> {
    let Some(user_id) = req.user_id else {
        // Анонимам → тренды (без кэша)
        return app
            .repo
            .recommendations
            .get_trending(req.limit)
            .await
            .map(Json);
    };

    let key = req.cache_key("recs:user");

    if req.skip_cache {
        app.repo
            .recommendations
            .get_for_user(user_id, &req)
            .await
            .map(Json)
    } else {
        cached(&app, &key, 600, || async {
            app.repo.recommendations.get_for_user(user_id, &req).await
        })
        .await
        .map(Json)
    }
}

/// `GET /v1/trending?city=...`
#[instrument(skip(app))]
pub async fn get_trending(
    State(app): State<AppState>,
    Query(city): Query<Option<String>>,
) -> AppResult<Json<SearchResp>> {
    app.repo
        .event
        .get_trending(city.as_deref(), 20)
        .await
        .map(Json)
}

/// `GET /v1/events/{id}/comments?depth=3&cursor=...`
#[instrument(skip(app))]
pub async fn get_thread_comments(
    State(app): State<AppState>,
    Path(event_id): Path<EventId>,
    Query(params): Query<CommentParams>,
) -> AppResult<Json<CommentThreadResp>> {
    // Репозиторий возвращает готовый тред с метаданными
    app.repo
        .social
        .get_thread(event_id, &params)
        .await
        .map(Json)
}

/// `POST /v1/events/{id}/reviews`
#[instrument(skip(app))]
pub async fn submit_review(
    State(app): State<AppState>,
    Path(event_id): Path<EventId>,
    Json(req): Json<ReviewReq>,
) -> AppResult<Json<OkResp>> {
    app.repo
        .social
        .submit_review(event_id, &req)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `GET /v1/events/{id}/media?type=image&cursor=...`
#[instrument(skip(app))]
pub async fn get_event_media(
    State(app): State<AppState>,
    Path(event_id): Path<EventId>,
    Query(params): Query<MediaParams>,
) -> AppResult<Json<MediaGalleryResp>> {
    // Репозиторий возвращает готовую галерею
    app.repo
        .media
        .get_by_entity(EntityType::Event, event_id, &params)
        .await
        .map(Json)
}

/// `POST /v1/media/{id}/react`
#[instrument(skip(app))]
pub async fn react_to_media(
    State(app): State<AppState>,
    Path(media_id): Path<MediaId>,
    Json(req): Json<ReactReq>, // ReactReq { reaction_type: MediaReaction }
) -> AppResult<Json<OkResp>> {
    // req.reaction_type уже валидирован при десериализации
    app.repo
        .media
        .react(media_id, req.user_id, req.reaction_type) // ← передаём напрямую
        .await
        .map(|_| Json(OkResp { ok: true })) // ← () → OkResp
}

/// `POST /v1/actions/log`
#[instrument(skip(app))]
pub async fn log_user_action(
    State(app): State<AppState>,
    Json(req): Json<LogActionReq>,
) -> AppResult<Json<OkResp>> {
    app.repo
        .social
        .log_action(&req)
        .await
        .map(|_: ()| Json(OkResp { ok: true }))
}

/// `POST /v1/search`
#[instrument(skip(app))]
pub async fn search_events(
    State(app): State<AppState>,
    Json(req): Json<SearchReq>,
) -> AppResult<Json<SearchResp>> {
    let key = crate::cache_key!("events:search", req);

    cached(&app, &key, 300, || async {
        app.repo.event.search(&req).await
    })
    .await
    .map(Json)
}

// ============================================================================
// === AUTH HANDLERS (UserId из middleware) ===================================
// ============================================================================

/// `GET /v1/users/me/subscriptions`
#[instrument(skip(app))]
pub async fn get_my_subscriptions(
    State(app): State<AppState>,
    user_id: UserId,
) -> AppResult<Json<Vec<SubscriptionItem>>> {
    app.repo.user.get_subscriptions(user_id).await.map(Json)
}

/// `POST /v1/users/me/subscriptions/{channel_id}`
#[instrument(skip(app))]
pub async fn subscribe_channel(
    State(app): State<AppState>,
    Path(channel_id): Path<ChannelId>,
    user_id: UserId,
) -> AppResult<Json<OkResp>> {
    app.repo
        .user
        .subscribe(user_id, channel_id)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `DELETE /v1/users/me/subscriptions/{channel_id}`
#[instrument(skip(app))]
pub async fn unsubscribe_channel(
    State(app): State<AppState>,
    Path(channel_id): Path<ChannelId>,
    user_id: UserId,
) -> AppResult<Json<OkResp>> {
    app.repo
        .user
        .unsubscribe(user_id, channel_id)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `PUT /v1/users/me/locale`
#[instrument(skip(app))]
pub async fn update_locale(
    State(app): State<AppState>,
    user_id: UserId,
    Json(req): Json<LocaleReq>,
) -> AppResult<Json<OkResp>> {
    app.repo
        .user
        .update_locale(user_id, &req)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `POST /v1/events` — создание события (только владелец канала)
#[instrument(skip(app))]
pub async fn create_event(
    State(app): State<AppState>,
    user_id: UserId,
    Json(req): Json<CreateEventReq>,
) -> AppResult<Json<EventBrief>> {
    if !app
        .repo
        .user
        .is_channel_owner(user_id, req.channel_id)
        .await?
    {
        return Err(AppError::Forbidden("Channel access denied".into()));
    }

    // Репозиторий создаёт событие И сразу возвращает готовый EventBrief
    app.repo
        .event
        .create_with_check(user_id, &req)
        .await
        .map(Json)
}

// ============================================================================
// === ADMIN HANDLERS =========================================================
// ============================================================================

/// `GET /v1/admin/moderation/queue?limit=50`
#[instrument(skip(app))]
pub async fn get_moderation_queue(
    State(app): State<AppState>,
    Query(limit): Query<Option<i32>>,
) -> AppResult<Json<Vec<ModerationItem>>> {
    app.repo
        .moderation
        .get_queue(limit.unwrap_or(50))
        .await
        .map(Json)
}

/// `POST /v1/admin/moderation/{entity_type}/{id}`
#[instrument(skip(app))]
pub async fn apply_moderation(
    State(app): State<AppState>,
    Path((entity_type, entity_id)): Path<(String, i64)>,
    user_id: UserId,
    Json(req): Json<ModerateReq>,
) -> AppResult<Json<OkResp>> {
    let et = entity_type
        .parse::<EntityType>()
        .map_err(|_| AppError::Validation("Invalid entity_type".into()))?;

    app.repo
        .moderation
        .apply(et, entity_id, &req.action, user_id, req.reason.as_deref())
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `POST /v1/admin/osint/enqueue`
#[instrument(skip(app))]
pub async fn enqueue_osint(
    State(app): State<AppState>,
    Json(req): Json<OsintReq>,
) -> AppResult<Json<OkResp>> {
    app.repo
        .osint
        .enqueue(&req.source_url, req.priority)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `POST /v1/admin/notifications/schedule`
#[instrument(skip(app))]
pub async fn schedule_notification(
    State(app): State<AppState>,
    Json(req): Json<NotifyReq>,
) -> AppResult<Json<ScheduledResp>> {
    // Репозиторий возвращает уже с ID
    app.repo
        .notification
        .schedule(req.user_id, &req.ntype, &req.payload, req.at)
        .await
        .map(Json)
}

// ============================================================================
// === INTERNAL ==============================================================
// ============================================================================

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

#[instrument(skip(app))]
pub async fn readiness_check(State(app): State<AppState>) -> AppResult<Json<serde_json::Value>> {
    sqlx::query("SELECT 1")
        .fetch_one(&app.repo.event.pool)
        .await
        .map_err(AppError::Db)?;

    let mut conn = app.redis.get().await?;
    let _: () = conn.ping().await?;

    Ok(Json(serde_json::json!({"status": "ready"})))
}
