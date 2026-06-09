// src/db/user.rs
use crate::app::app_error::AppResult;
use crate::types::ids::{ChannelId, UserId};
use crate::types::requests::LocaleReq;
use crate::types::responses::SubscriptionItem;
use pgvector::Vector;
use sqlx::PgPool;
use tracing::instrument;

#[derive(Clone)]
pub struct UserRepo {
    pub pool: PgPool,
}

impl UserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    #[instrument(skip(self))]
    pub async fn get_subscriptions(&self, _user_id: UserId) -> AppResult<Vec<SubscriptionItem>> {
        // queries/users_moderation_osint.sql -> get_subscribed_channels_prefs (адаптировать под ответ)
        todo!("SELECT channel_id, title, subscribed_at FROM user_channel_subscriptions JOIN channels ... WHERE user_id = $1");
    }

    #[instrument(skip(self))]
    pub async fn subscribe(&self, _user_id: UserId, _channel_id: ChannelId) -> AppResult<()> {
        todo!("INSERT INTO user_channel_subscriptions (user_id, channel_id) VALUES ($1, $2) ON CONFLICT DO NOTHING");
    }

    #[instrument(skip(self))]
    pub async fn unsubscribe(&self, _user_id: UserId, _channel_id: ChannelId) -> AppResult<()> {
        todo!("DELETE FROM user_channel_subscriptions WHERE user_id = $1 AND channel_id = $2");
    }

    #[instrument(skip(self))]
    pub async fn update_locale(&self, _user_id: UserId, _req: &LocaleReq) -> AppResult<()> {
        // queries/users_moderation_osint.sql -> upsert_user_locale
        todo!("INSERT INTO user_locale_settings ... ON CONFLICT (user_id) DO UPDATE SET ...");
    }

    #[instrument(skip(self))]
    pub async fn is_channel_owner(
        &self,
        user_id: UserId,
        channel_id: ChannelId,
    ) -> AppResult<bool> {
        todo!("");
    }

    #[instrument(skip(self))]
    pub async fn get_preference_vector(&self, user_id: UserId) -> AppResult<Vector> {
        todo!("SELECT preference_vector FROM users WHERE id = $1");
    }

    #[instrument(skip(self))]
    pub async fn update_preference_vector(&self, user_id: UserId, vec: &Vector) -> AppResult<()> {
        todo!("UPDATE users SET preference_vector = $1, updated_at = NOW() WHERE id = $2");
    }
}
