use axum::{
    middleware::{self},
    routing::{delete, get, post, put},
    Router,
};

use crate::app::server_http::{
    handlers,
    middleware::{add_request_id, admin_guard, auth_middleware, log_requests},
};

use crate::AppState;

/// Сборка всех API-роутов с префиксом /v1
pub fn api_router(state: AppState) -> Router<AppState> {
    // === Публичные роуты (доступны всем) ===
    let public_routes = Router::new()
        // События
        .route("/events", get(handlers::list_events)) // GET /v1/events?status=upcoming&city=...
        .route("/events/{id}", get(handlers::get_event)) // GET /v1/events/123
        .route("/archive", get(handlers::get_archive)) // GET /v1/archive?page=1
        // Рекомендации (тяжёлый Rust-скоринг)
        .route("/recommendations", post(handlers::get_recommendations)) // POST /v1/recommendations {lat, lon, tags...}
        .route("/trending", get(handlers::get_trending)) // GET /v1/trending?city=moscow
        // Социальное: комментарии, отзывы, медиа
        .route("/events/{id}/comments", get(handlers::get_thread_comments)) // GET /v1/events/123/comments
        .route("/events/{id}/reviews", post(handlers::submit_review)) // POST /v1/events/123/reviews
        .route("/events/{id}/media", get(handlers::get_event_media)) // GET /v1/events/123/media
        .route("/media/{id}/react", post(handlers::react_to_media)) // POST /v1/media/456/react {type: "like"}
        // Пользовательские действия (логирование поведения)
        .route("/actions/log", post(handlers::log_user_action)) // POST /v1/actions/log {event_id, action, rating}
        // Поиск (гибрид: текст + гео + фильтры)
        .route("/search", post(handlers::search_events)); // POST /v1/search {query, lat, lon, filters...}

    // === Авторизованные роуты (требуют JWT) ===
    let user_routes = Router::new()
        // Управление подписками
        .route(
            "/users/me/subscriptions",
            get(handlers::get_my_subscriptions),
        )
        .route(
            "/users/me/subscriptions/{channel_id}",
            post(handlers::subscribe_channel),
        )
        .route(
            "/users/me/subscriptions/{channel_id}",
            delete(handlers::unsubscribe_channel),
        )
        // Настройки локали
        .route("/users/me/locale", put(handlers::update_locale))
        // Создание событий (только для владельцев каналов)
        .route("/events", post(handlers::create_event))
        // Слой JWT-валидации
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // === Админские роуты (требуют role=admin/moderator) ===
    let admin_routes = Router::new()
        // Очередь модерации
        .route(
            "/admin/moderation/queue",
            get(handlers::get_moderation_queue),
        )
        .route(
            "/admin/moderation/{entity_type}/{id}",
            post(handlers::apply_moderation),
        )
        // OSINT-очередь (внутренний инструмент)
        .route("/admin/osint/enqueue", post(handlers::enqueue_osint))
        // Уведомления (админ-рассылки)
        .route(
            "/admin/notifications/schedule",
            post(handlers::schedule_notification),
        )
        // Порядок слоёв важен! Сначала auth (внутренний), потом admin_guard (внешний)
        .layer(middleware::from_fn(admin_guard))
        .layer(middleware::from_fn_with_state(state, auth_middleware));

    // === Внутренние роуты (health, metrics — без префикса /v1) ===
    // let internal_routes = Router::new().route("/ready", get(handlers::readiness_check)); // GET /ready (проверка БД/Redis)

    // === Сборка финального роутера ===
    Router::new()
        // Публичные + авторизованные + админские → под префиксом /v1
        .nest("/v1", public_routes.merge(user_routes).merge(admin_routes))
        // Внутренние роуты → без префикса (для K8s, Prometheus)
        // Глобальные middleware (порядок важен!)
        .layer(middleware::from_fn(add_request_id)) // 1. Генерируем request_id
        .layer(middleware::from_fn(log_requests)) // 2. Логируем с этим ID
                                                  // .layer(middleware::from_fn(auth_middleware)) // 3. ← Раскомментируй, когда добавишь auth
                                                  // .layer(middleware::from_fn(admin_middleware)) // 4. ← Для админ-роутов
                                                  // .layer(CorsLayer::permissive()) // ← Добавь при необходимости CORS
}
