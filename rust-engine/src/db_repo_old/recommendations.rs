// src/services/recommender.rs
use crate::error::AppError;
use crate::repos::{EventRepo, UserRepo};
use crate::types::{ChannelId, EventCandidate, EventId, Recommendation, UserId};
use std::collections::HashSet;

pub struct RecommenderService {
    users: UserRepo,
    events: EventRepo,
}

impl RecommenderService {
    pub fn new(users: UserRepo, events: EventRepo) -> Self {
        Self { users, events }
    }

    pub async fn get_recommendations(
        &self,
        user_id: UserId,
        _target_channel: ChannelId, // можно использовать для буста
        lat: f64,
        lon: f64,
        limit: usize,
    ) -> Result<Vec<Recommendation>, AppError> {
        // 1. Загружаем данные (параллельно можно через tokio::join!)
        let (excluded, subs, candidates) = tokio::try_join!(
            self.users.get_excluded(user_id),
            self.users.get_subscriptions(user_id),
            self.events.get_candidates()
        )?;

        // 2. Скоринг
        let mut scored: Vec<Recommendation> = candidates
            .into_iter()
            .filter(|c| !excluded.contains(&c.event_id))
            .map(|c| {
                let sub_boost = if subs.contains(&c.channel_id) {
                    0.4
                } else {
                    0.1
                };
                let geo_boost = calc_geo_boost(lat, lon, c.venue_lat, c.venue_lon);

                Recommendation {
                    event_id: c.event_id,
                    title: c.title,
                    channel_id: c.channel_id,
                    score: sub_boost + geo_boost + 0.1, // база 0.1
                    start_at: chrono::Utc::now(),       // заглушка, в проде брать из кандидата
                    venue_lat: c.venue_lat,
                    venue_lon: c.venue_lon,
                }
            })
            .collect();

        // 3. Сортировка + обрезка
        scored.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        scored.truncate(limit);
        Ok(scored)
    }
}

// rust_engine/src/services/recommender.rs
use async_trait::async_trait;
use bb8::Pool;
use bb8_redis::{
    redis::{AsyncCommands, Value},
    RedisConnectionManager,
};
use serde_json;
use tracing::{debug, warn};

use crate::api::{requests::*, responses::*, traits::*};
use crate::config::AppConfig;
use crate::error::{AppError, AppResult};
use crate::repos::DbRepo;
use crate::types::{ChannelId, UserId};

pub struct RecommenderServiceImpl {
    db: DbRepo,
    redis_pool: Pool<RedisConnectionManager>,
    cfg: AppConfig,
}

impl RecommenderServiceImpl {
    pub fn new(db: DbRepo, redis_pool: Pool<RedisConnectionManager>, cfg: AppConfig) -> Self {
        Self {
            db,
            redis_pool,
            cfg,
        }
    }

    /// Внутренний метод: вычисление рекомендаций (тяжёлая логика)
    async fn compute_recommendations(
        &self,
        req: &GetRecommendationsReq,
    ) -> AppResult<Vec<Recommendation>> {
        // 1. Получить кандидатов из БД (быстрый запрос, без скоринга)
        let candidates = self
            .db
            .event
            .get_candidates("published".to_string(), "recurring".to_string(), false)
            .await?;

        // 2. Если есть пользователь — загрузить профиль для персонализации
        let profile = if let Some(user_id) = req.user_id {
            Some(self.db.user.get_profile(user_id).await?)
        } else {
            None
        };

        // 3. Скоринг в Rust (веса, гео-буст, исключение посещённого)
        let mut scored: Vec<Recommendation> = candidates
            .into_iter()
            .map(|c| self.score_candidate(&c, profile.as_ref(), req))
            .filter(|r| r.score > 0.1) // отсечь слабых кандидатов
            .collect();

        // 4. Сортировка + лимит
        scored.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        scored.truncate(req.limit.unwrap_or(20) as usize);

        Ok(scored)
    }

    /// Функция скоринга одного кандидата (чистая, тестируемая)
    fn score_candidate(
        &self,
        candidate: &EventCandidate,
        profile: Option<&UserProfile>,
        req: &GetRecommendationsReq,
    ) -> Recommendation {
        let mut score = 0.0;
        let mut reason = None;

        // Канальный вес
        if let Some(profile) = profile {
            if profile.subscribed_channels.contains(&candidate.channel_id) {
                score += 0.5;
                reason = Some("по подписке".into());
            }
        } else if req.channel_id == Some(candidate.channel_id) {
            score += 0.35;
            reason = Some("выбранный канал".into());
        } else {
            score += 0.15;
        }

        // Гео-буст (упрощённый, в проде — Haversine)
        if let (Some(profile), Some(lat), Some(lon)) = (profile, req.lat, req.lon) {
            if let (Some(c_lat), Some(c_lon)) = (candidate.venue_lat, candidate.venue_lon) {
                let dist = haversine_distance(lat, lon, c_lat, c_lon);
                if dist < 10.0 {
                    score += 0.4;
                    reason = Some("рядом с вами".into());
                } else if dist < 30.0 {
                    score += 0.2;
                }
            }
        }

        // Исключение посещённого
        if let Some(profile) = profile {
            if profile.excluded_events.contains(&candidate.event_id) {
                return Recommendation {
                    event_id: candidate.event_id,
                    title: candidate.title.clone(),
                    channel_id: candidate.channel_id,
                    score: 0.0,                   // будет отфильтровано
                    start_at: chrono::Utc::now(), // заглушка, в реальности из кандидата
                    venue_lat: candidate.venue_lat,
                    venue_lon: candidate.venue_lon,
                    reason: None,
                };
            }
        }

        Recommendation {
            event_id: candidate.event_id,
            title: candidate.title.clone(),
            channel_id: candidate.channel_id,
            score,
            start_at: chrono::Utc::now(), // заглушка
            venue_lat: candidate.venue_lat,
            venue_lon: candidate.venue_lon,
            reason,
        }
    }
}

#[async_trait]
impl RecommendationService for RecommenderServiceImpl {
    async fn get_recommendations(
        &self,
        req: GetRecommendationsReq,
    ) -> AppResult<Vec<Recommendation>> {
        // Ключ кэша с группировкой по времени (уменьшает дробление)
        let cache_key = req.cache_key("rec", self.cfg.rec_cache_ttl_sec / 60);

        // 1. Пробуем кэш (если не запрошен пересчёт)
        if !req.skip_cache {
            let mut conn = self.redis_pool.get().await?;
            if let Ok(Value::BulkString(cached)) = conn.get::<_, Value>(&cache_key).await {
                if let Ok(recs) = serde_json::from_slice::<Vec<Recommendation>>(&cached) {
                    debug!("Cache hit for key: {}", cache_key);
                    return Ok(recs);
                }
            }
        }

        // 2. Считаем (тяжёлая операция)
        let recs = self.compute_recommendations(&req).await?;

        // 3. Асинхронно сохраняем в кэш (не блокируем ответ)
        // Используем spawn, чтобы не ждать завершения записи
        let redis_pool = self.redis_pool.clone();
        let cache_key_clone = cache_key.clone();
        let ttl = self.cfg.rec_cache_ttl_sec;
        let recs_clone = recs.clone();

        tokio::spawn(async move {
            if let Ok(mut conn) = redis_pool.get().await {
                if let Ok(json) = serde_json::to_vec(&recs_clone) {
                    let _ = conn.set_ex(&cache_key_clone, &json, ttl).await;
                }
            }
        });

        Ok(recs)
    }

    async fn recalculate_for_user(
        &self,
        user_id: UserId,
        lat: Option<f64>,
        lon: Option<f64>,
    ) -> AppResult<Vec<Recommendation>> {
        // Принудительный пересчёт + инвалидация кэша
        let req = GetRecommendationsReq {
            user_id: Some(user_id),
            channel_id: None,
            lat,
            lon,
            limit: Some(20),
            skip_cache: true,
        };

        let recs = self.compute_recommendations(&req).await?;

        // Инвалидируем старый кэш (опционально)
        let cache_key = req.cache_key("rec", self.cfg.rec_cache_ttl_sec / 60);
        let mut conn = self.redis_pool.get().await?;
        let _ = conn.del::<_, i64>(&cache_key).await;

        Ok(recs)
    }
}
