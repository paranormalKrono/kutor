use sha2::{Digest, Sha256};

use crate::types::{cache_key::CacheKey, requests::SearchReq};

impl Default for SearchReq {
    fn default() -> Self {
        Self {
            query: None,
            date_from: None,
            date_to: None,
            tag: None,
            tag_ids: None,
            lat: None,
            lon: None,
            radius_km: None,
            channel_id: None,
            status: None,
            limit: 20,
            cursor: None,
            lang: None,
        }
    }
}

impl CacheKey for SearchReq {
    fn cache_key(&self, prefix: &str) -> String {
        // Используем существующий метод с хешированием
        self.cache_key(prefix) // да, метод называется так же — это ок
    }
}

impl SearchReq {
    /// Детерминированный ключ кэша (не зависит от порядка полей, без времени)
    fn cache_key(&self, prefix: &str) -> String {
        let mut hasher = Sha256::new();

        // Детерминированный порядок + нормализация
        hasher.update(self.query.as_deref().unwrap_or(""));
        hasher.update(
            self.date_from
                .map(|d| d.timestamp())
                .unwrap_or(0)
                .to_string(),
        );
        hasher.update(self.date_to.map(|d| d.timestamp()).unwrap_or(0).to_string());
        hasher.update(self.tag.as_deref().unwrap_or(""));
        hasher.update(format!("{:.4}", self.lat.unwrap_or(0.0))); // ~10м точность
        hasher.update(format!("{:.4}", self.lon.unwrap_or(0.0)));
        hasher.update(self.radius_km.unwrap_or(0.0).to_string());
        hasher.update(self.channel_id.map(|id| id.0).unwrap_or(0).to_string());
        hasher.update(self.limit.to_string());
        hasher.update(self.cursor.as_deref().unwrap_or(""));
        hasher.update(self.lang.as_deref().unwrap_or("ru"));

        format!("{}:{}", prefix, hex::encode(hasher.finalize()))
    }

    /// Генерирует "широкие" ключи для инвалидации кэша
    /// Возвращает список паттернов, которые нужно удалить из Redis
    pub fn invalidation_patterns(&self) -> Vec<String> {
        let mut patterns = Vec::new();

        // Базовый префикс для поиска
        patterns.push("events:list:*".to_string());
        patterns.push("events:search:*".to_string());

        // Если есть channel_id — инвалидируем только его
        if let Some(cid) = self.channel_id {
            patterns.push(format!("events:list:*:{}:*", cid.0));
            patterns.push(format!("events:search:*:{}:*", cid.0));
        }

        // Если есть tag — инвалидируем по тегу
        if let Some(ref tag) = self.tag {
            patterns.push(format!("events:list:*:*:{}:*", tag));
        }
        if let Some(ref tag_ids) = self.tag_ids {
            for tid in tag_ids {
                patterns.push(format!("events:list:*:*:{}:*", tid.0));
            }
        }

        // Если есть гео — инвалидируем по городу (приблизительно)
        if let (Some(lat), Some(lon)) = (self.lat, self.lon) {
            // Грубая "корзина" ~100 км для гео-инвалидации
            let lat_bucket = (lat * 10.0).round() as i64;
            let lon_bucket = (lon * 10.0).round() as i64;
            patterns.push(format!("events:list:*:geo:{}:{}:*", lat_bucket, lon_bucket));
        }

        patterns
    }
}
