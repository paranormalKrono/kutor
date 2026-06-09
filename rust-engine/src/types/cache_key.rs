// rust_engine/src/types/cache_key.rs

use crate::types::enums::EntityType;

/// Контекст для генерации кэш-ключей: тип сущности + ID
#[derive(Debug, Clone)]
pub struct EntityCtx {
    pub entity_type: EntityType,
    pub entity_id: i64,
}

/// Типы, которые генерируют ключ самостоятельно (префикс + свои данные)
/// Примеры: EventId, SearchReq (с хешем), UserId
pub trait CacheKey {
    fn cache_key(&self, prefix: &str) -> String;
}

/// Типы, которым нужен внешний контекст для генерации ключа
/// Пример: CommentParams нужен EventId, MediaParams нужен EntityType+id
pub trait CacheKeyWith<Ctx> {
    fn cache_key_with(&self, prefix: &str, ctx: &Ctx) -> String;
}
