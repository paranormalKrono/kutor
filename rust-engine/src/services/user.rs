// rust_engine/src/services/user.rs
use crate::app::app_error::{AppError, AppResult};
use crate::db::UserRepo;
use crate::types::ids::*;
use crate::types::requests::*;
use crate::types::responses::*;

#[derive(Clone)]
pub struct UserService {
    repo: UserRepo,
}

impl UserService {
    pub fn new(repo: UserRepo) -> Self {
        Self { repo }
    }

    /// Подписки: UserId → Vec<SubscriptionItem>
    pub async fn get_subscriptions(&self, user_id: UserId) -> AppResult<Vec<SubscriptionItem>> {
        // TODO: repo.get_subscriptions(user_id)
        todo!()
    }

    /// Подписка: UserId + ChannelId → ()
    pub async fn subscribe(&self, user_id: UserId, channel_id: ChannelId) -> AppResult<()> {
        // TODO: repo.subscribe(user_id, channel_id)
        todo!()
    }

    /// Отписка: UserId + ChannelId → ()
    pub async fn unsubscribe(&self, user_id: UserId, channel_id: ChannelId) -> AppResult<()> {
        // TODO: repo.unsubscribe(user_id, channel_id)
        todo!()
    }

    /// Локаль: UserId + LocaleReq → ()
    pub async fn update_locale(&self, user_id: UserId, req: &LocaleReq) -> AppResult<()> {
        // TODO: repo.update_locale(user_id, req)
        // Валидация уже прошла в хендлере/парсере
        todo!()
    }

    /// Права: UserId + ChannelId → bool
    pub async fn is_channel_owner(
        &self,
        user_id: UserId,
        channel_id: ChannelId,
    ) -> AppResult<bool> {
        // TODO: repo.is_channel_owner(user_id, channel_id)
        todo!()
    }

    /// Для бота: telegram_id → UserId
    pub async fn get_or_create_by_telegram_id(&self, telegram_id: i64) -> AppResult<UserId> {
        // TODO: repo.get_or_create_by_telegram_id(telegram_id)
        todo!()
    }
}
