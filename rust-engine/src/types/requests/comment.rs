use crate::types::cache_key::CacheKeyWith;
use crate::types::ids::EventId;
use crate::types::requests::CommentParams;

impl CacheKeyWith<EventId> for CommentParams {
    fn cache_key_with(&self, prefix: &str, ctx: &EventId) -> String {
        format!("{}:{}:{}:{}", prefix, ctx.0, self.max_depth, self.limit)
    }
}
