// rust_engine/src/services.rs

use crate::{app::cache::CacheManager, db::DbRepo, types::ids::ChannelId};

pub mod event;
pub mod media;
pub mod moderation;
pub mod notification;
pub mod osint;
pub mod prototype;
pub mod recommendations;
pub mod social;
pub mod user;

pub use event::EventService;
pub use media::MediaService;
pub use moderation::ModerationService;
pub use notification::NotificationService;
pub use osint::OsintService;
pub use prototype::PrototypeService;
pub use recommendations::RecommendationService;
pub use social::SocialService;
pub use user::UserService;

#[derive(Clone)]
pub struct ServiceLayer {
    pub event: EventService,
    pub recommendations: RecommendationService,
    pub social: SocialService,
    pub user: UserService,
    pub moderation: ModerationService,
    pub osint: OsintService,
    pub notification: NotificationService,
    pub media: MediaService,
    pub prototype: PrototypeService,
}

impl ServiceLayer {
    pub fn new(db_repo: DbRepo, cache_manager: CacheManager, osint_channel: ChannelId) -> Self {
        Self {
            event: EventService::new(db_repo.event.clone(), cache_manager.clone()),
            recommendations: RecommendationService::new(
                db_repo.recommendations.clone(),
                db_repo.prototype.clone(),
                cache_manager.clone(),
            ),
            social: SocialService::new(db_repo.social.clone()),
            user: UserService::new(db_repo.user.clone()),
            moderation: ModerationService::new(db_repo.moderation.clone()),
            osint: OsintService::new(
                db_repo.osint.clone(),
                db_repo.event.clone(),
                cache_manager.clone(),
                osint_channel,
            ),
            notification: NotificationService::new(db_repo.notification.clone(), cache_manager),
            media: MediaService::new(db_repo.media.clone()),
            prototype: PrototypeService::new(db_repo.prototype.clone()),
        }
    }
}
