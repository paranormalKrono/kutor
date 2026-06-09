use crate::types::{cache_key::CacheKey, requests::RecReq};

impl CacheKey for RecReq {
    fn cache_key(&self, prefix: &str) -> String {
        // Используем существующий метод с хешированием
        self.cache_key(prefix) // да, метод называется так же — это ок
    }
}

impl RecReq {
    /// Ключ кэша с "корзиной" по времени (уменьшает дробление при частых запросах)
    fn cache_key(&self, prefix: &str) -> String {
        // Время в "корзинах" по 5 минут → меньше ключей, выше hit-rate
        let time_bucket = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            / 300; // 5 минут

        format!(
            "{}:{}:{}:{:.4}:{:.4}:{}:{}",
            prefix,
            self.user_id.map(|id| id.0).unwrap_or(0),
            self.channel_id.map(|id| id.0).unwrap_or(0),
            self.lat.unwrap_or(0.0),
            self.lon.unwrap_or(0.0),
            self.limit,
            time_bucket
        )
    }
}
