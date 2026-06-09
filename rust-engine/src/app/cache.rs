// rust_engine/src/app/cache.rs
use redis::AsyncCommands;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::Arc;
use tracing::{error, info, warn};

use crate::app::app_error::AppResult;
use crate::types::ids::*;
use crate::types::requests::SearchReq;

/// Высокоуровневый менеджер кэша
/// Скрывает всю грязь с Redis, паттернами и асинхронностью
#[derive(Clone)]
pub struct CacheManager {
    redis: Arc<bb8_redis::bb8::Pool<bb8_redis::RedisConnectionManager>>,
}

impl CacheManager {
    pub fn new(redis: Arc<bb8_redis::bb8::Pool<bb8_redis::RedisConnectionManager>>) -> Self {
        Self { redis }
    }

    /// Универсальный кэш-обёртка:
    /// 1. Пытается прочитать из Redis
    /// 2. Если промах — вызывает fallback
    /// 3. Пишет результат в кэш (ошибка записи не ломает запрос)
    ///
    /// TTL в секундах. Ключ должен быть уникальным для набора параметров.
    pub async fn cached<T, F, Fut>(&self, key: &str, ttl_seconds: u64, fallback: F) -> AppResult<T>
    where
        T: Serialize + DeserializeOwned + Clone,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = AppResult<T>>,
    {
        // 1. Try Redis (ошибка чтения ≠ провал)
        if let Ok(mut conn) = self.redis.get().await {
            match conn.get::<_, String>(key).await {
                Ok(val) => {
                    if let Ok(parsed) = serde_json::from_str(&val) {
                        return Ok(parsed);
                    }
                    warn!("Cache miss: failed to parse key={}", key);
                }
                Err(e) => warn!("Cache read error key={}: {}", key, e),
            }
        }

        // 2. Miss → fallback ❌ Ошибка Redis или промах → идём в БД
        tracing::warn!(key, "Cache miss or Redis error, falling back to DB");
        let result: T = fallback().await?;

        // 3. Write cache (ошибка записи ≠ провал, но логируем)
        if let Ok(mut conn) = self.redis.get().await {
            match serde_json::to_string(&result) {
                Ok(serialized) => {
                    // Явный тип () для set_ex
                    if let Err(e) = conn.set_ex::<_, _, ()>(key, serialized, ttl_seconds).await {
                        warn!("Cache write error key={}: {}", key, e);
                    }
                }
                Err(e) => {
                    error!("Cache serialization error key={}: {}", key, e);
                }
            }
        }

        Ok(result)
    }

    // ===== Точечная инвалидация =====

    /// Удалить кэш деталей события
    pub async fn invalidate_event_detail(&self, event_id: EventId) -> AppResult<()> {
        self.del(&format!("event:detail:{}", event_id.0)).await
    }

    /// Удалить кэш галереи события
    pub async fn invalidate_event_media(&self, event_id: EventId) -> AppResult<()> {
        self.del_pattern(&format!("media:gallery:{}:*", event_id.0))
            .await
    }

    /// Удалить кэш комментариев события
    pub async fn invalidate_event_comments(&self, event_id: EventId) -> AppResult<()> {
        self.del_pattern(&format!("event:comments:{}:*", event_id.0))
            .await
    }

    // ===== Массовая инвалидация =====

    /// Инвалидировать поисковые запросы по паттернам из SearchReq
    pub async fn invalidate_search_patterns(&self, req: &SearchReq) {
        for pattern in req.invalidation_patterns() {
            let _ = self.del_pattern(&pattern).await;
        }
    }

    /// Инвалидировать всё, что связано с каналом (поиск, тренды)
    pub async fn invalidate_channel(&self, channel_id: ChannelId) {
        let patterns = [
            format!("events:list:*:{}:*", channel_id.0),
            format!("events:search:*:{}:*", channel_id.0),
            format!("trending:channel:{}", channel_id.0),
        ];
        for p in patterns {
            let _ = self.del_pattern(&p).await;
        }
    }

    // ===== Комбинированные сценарии =====

    /// Событие изменилось → инвалидировать всё связанное
    pub async fn invalidate_event(&self, event_id: EventId, req: Option<&SearchReq>) {
        let _ = self.invalidate_event_detail(event_id).await;
        let _ = self.invalidate_event_comments(event_id).await;
        let _ = self.invalidate_event_media(event_id).await;

        if let Some(r) = req {
            self.invalidate_search_patterns(r).await;
        } else {
            // Если нет контекста поиска — инвалидируем широко
            let _ = self.del_pattern("events:list:*").await;
            let _ = self.del_pattern("events:search:*").await;
        }
    }

    // ===== Внутренние утилиты =====

    async fn del(&self, key: &str) -> AppResult<()> {
        let mut conn = self.redis.get().await?;
        let _: () = conn.unlink(key).await?;
        info!(key = %key, "Cache key deleted");
        Ok(())
    }

    async fn del_pattern(&self, pattern: &str) -> AppResult<()> {
        let mut conn = self.redis.get().await?;

        // Собираем ключи (итератор дропается в блоке)
        let mut keys: Vec<String> = Vec::new();
        {
            let mut iter: redis::AsyncIter<String> = conn.scan_match(pattern).await?;
            while let Some(Ok(key)) = iter.next_item().await {
                keys.push(key);
            }
        }

        if !keys.is_empty() {
            let key_refs: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
            let _: () = conn.unlink(key_refs).await?;
            info!(pattern = %pattern, count = keys.len(), "Cache pattern invalidated");
        }
        Ok(())
    }

    /// Инвалидировать кэш по ID медиа (если не знаем event_id)
    pub async fn invalidate_event_media_by_id(&self, media_id: MediaId) {
        let _ = self
            .del_pattern(&format!("media:gallery:*:{}", media_id.0))
            .await;
        let _ = self.del_pattern(&format!("event:detail:*")).await; // консервативно
    }
}
