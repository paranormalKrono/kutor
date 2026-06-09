// rust_engine/src/server_http/handlers.rs

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};
use redis::AsyncCommands;
use tracing::instrument;

use crate::types::cache_key::CacheKey;
use crate::{
    app::{
        app_error::{AppError, AppResult},
        server_http::requests::EventFilter,
    },
    types::{
        cache_key::{CacheKeyWith, EntityCtx},
        enums::EntityType,
        ids::*,
        requests::*,
        responses::*,
    },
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

    let key = req.cache_key("events:list");

    // cached() теперь работает напрямую с SearchResp из репо
    app.cache
        .cached(&key, 300, || async {
            app.services.event.search(&req).await // ← Возвращает SearchResp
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
    let key = event_id.cache_key("event:detail");

    app.cache
        .cached(&key, 600, || async {
            app.services.event.get_by_id(event_id).await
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
    let key = req.cache_key("archive");

    app.cache
        .cached(&key, 600, || async {
            app.services.event.get_archive(&req).await
        })
        .await
        .map(Json)
}

/// `POST /v1/recommendations`
#[instrument(skip(app))]
pub async fn get_recommendations(
    State(app): State<AppState>,
    Json(req): Json<RecReq>,
) -> AppResult<Json<Vec<EventBrief>>> {
    let Some(_) = req.user_id else {
        // Анонимам → тренды (без кэша)
        return app
            .services
            .recommendations
            .get_trending(&req)
            .await
            .map(Json);
    };

    let key = req.cache_key("recs:user");

    if req.skip_cache {
        app.services
            .recommendations
            .get_for_user(&req)
            .await
            .map(Json)
    } else {
        app.cache
            .cached(&key, 600, || async {
                app.services.recommendations.get_for_user(&req).await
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
    app.services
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
    // ✅ Комбинируем ключи: префикс от event_id + хэш от параметров
    let key = params.cache_key_with("event:comments", &event_id);

    app.cache
        .cached(&key, 300, || async {
            app.services.social.get_thread(event_id, &params).await
        })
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
    app.services.social.submit_review(event_id, &req).await?;

    // === ИНВАЛИДАЦИЯ: явно, что меняем ===
    tokio::spawn(async move {
        app.cache.invalidate_event(event_id, None).await;
    });

    Ok(Json(OkResp { ok: true }))
}

/// `GET /v1/events/{id}/media?type=image&cursor=...`
#[instrument(skip(app))]
pub async fn get_event_media(
    State(app): State<AppState>,
    Path(event_id): Path<EventId>,
    Query(params): Query<MediaParams>,
) -> AppResult<Json<MediaGalleryResp>> {
    let ctx = EntityCtx {
        entity_type: EntityType::Event,
        entity_id: event_id.0,
    };
    let key = params.cache_key_with("media:gallery", &ctx);

    // Репозиторий возвращает готовую галерею
    app.cache
        .cached(&key, 300, || async {
            app.services
                .media
                .get_by_entity(EntityType::Event, event_id, &params)
                .await
        })
        .await
        .map(Json)
}

/// `POST /v1/media/{id}/react`
#[instrument(skip(app))]
pub async fn react_to_media(
    State(app): State<AppState>,
    Path(media_id): Path<MediaId>,
    Json(req): Json<ReactReq>,
) -> AppResult<Json<OkResp>> {
    app.services.media.react(&req).await?;

    tokio::spawn(async move {
        let _ = app.cache.invalidate_event_media_by_id(media_id).await;
    });

    Ok(Json(OkResp { ok: true }))
}

/// `POST /v1/actions/log`
#[instrument(skip(app))]
pub async fn log_user_action(
    State(app): State<AppState>,
    Json(req): Json<LogActionReq>,
) -> AppResult<Json<OkResp>> {
    app.services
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
    let key = req.cache_key("events:search");

    app.cache
        .cached(&key, 300, || async {
            app.services.event.search(&req).await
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
    Extension(user_id): Extension<UserId>,
) -> AppResult<Json<Vec<SubscriptionItem>>> {
    app.services.user.get_subscriptions(user_id).await.map(Json)
}

/// `POST /v1/users/me/subscriptions/{channel_id}`
#[instrument(skip(app))]
pub async fn subscribe_channel(
    State(app): State<AppState>,
    Path(channel_id): Path<ChannelId>,
    Extension(user_id): Extension<UserId>,
) -> AppResult<Json<OkResp>> {
    app.services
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
    Extension(user_id): Extension<UserId>,
) -> AppResult<Json<OkResp>> {
    app.services
        .user
        .unsubscribe(user_id, channel_id)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `PUT /v1/users/me/locale`
#[instrument(skip(app))]
pub async fn update_locale(
    State(app): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Json(req): Json<LocaleReq>,
) -> AppResult<Json<OkResp>> {
    app.services
        .user
        .update_locale(user_id, &req)
        .await
        .map(|_| Json(OkResp { ok: true }))
}

/// `POST /v1/events` — создание события (только владелец канала)
#[instrument(skip(app))]
pub async fn create_event(
    State(app): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Json(req): Json<CreateEventReq>,
) -> AppResult<Json<EventBrief>> {
    if !app
        .services
        .user
        .is_channel_owner(user_id, req.channel_id)
        .await?
    {
        return Err(AppError::Forbidden("Channel access denied".into()));
    }

    let event = app.services.event.create(&req, false).await?;

    tokio::spawn(async move {
        app.cache.invalidate_channel(req.channel_id).await;
    });

    Ok(Json(event))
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
    app.services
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
    Extension(user_id): Extension<UserId>,
    Json(req): Json<ModerateReq>,
) -> AppResult<Json<OkResp>> {
    let et = entity_type
        .parse::<EntityType>()
        .map_err(|_| AppError::Validation("Invalid entity_type".into()))?;

    app.services
        .moderation
        .apply(
            et.clone(),
            entity_id,
            &req.action,
            user_id,
            req.reason.as_deref(),
        )
        .await?;

    // === ИНВАЛИДАЦИЯ: по типу сущности ===
    if et == EntityType::Event {
        tokio::spawn(async move {
            app.cache.invalidate_event(EventId(entity_id), None).await;
        });
    }

    Ok(Json(OkResp { ok: true }))
}

/// `POST /v1/admin/osint/enqueue`
#[instrument(skip(app))]
pub async fn enqueue_osint(
    State(app): State<AppState>,
    Json(req): Json<OsintReq>,
) -> AppResult<Json<OkResp>> {
    app.services
        .osint
        .enqueue(&req)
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
    app.services.notification.schedule(&req).await.map(Json)
}
