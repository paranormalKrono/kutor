use crate::types::cache_key::{CacheKeyWith, EntityCtx};
use crate::types::enums::MediaType;
use crate::types::requests::MediaParams;

impl CacheKeyWith<EntityCtx> for MediaParams {
    fn cache_key_with(&self, prefix: &str, ctx: &EntityCtx) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            prefix,
            ctx.entity_type, // добавьте метод as_str() в EntityType
            ctx.entity_id,
            self.media_type
                .as_ref()
                .map(|t| t)
                .unwrap_or(&MediaType::Image),
            self.limit
        )
    }
}
