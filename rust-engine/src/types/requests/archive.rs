use crate::types::{cache_key::CacheKey, requests::GetArchiveReq};

impl CacheKey for GetArchiveReq {
    fn cache_key(&self, prefix: &str) -> String {
        // Используем существующий метод с хешированием
        self.cache_key(prefix) // да, метод называется так же — это ок
    }
}
impl GetArchiveReq {
    fn cache_key(&self, prefix: &str) -> String {
        // Простой ключ, т.к. архив меняется редко
        format!(
            "{}:archive:{}:{}:{}",
            prefix,
            self.channel_id.map(|id| id.0).unwrap_or(0),
            self.date_from.map(|d| d.timestamp()).unwrap_or(0),
            self.limit
        )
    }
}
