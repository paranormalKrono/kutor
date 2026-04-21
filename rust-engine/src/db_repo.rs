pub mod event;
pub mod media;
pub mod moderation;
pub mod notification;
pub mod osint;
pub mod recommendations;
pub mod social;
pub mod user;

pub use event::EventRepo;
pub use media::MediaRepo;
pub use moderation::ModerationRepo;
pub use notification::NotificationRepo;
pub use osint::OsintRepo;
pub use recommendations::RecommendationRepo;
pub use social::SocialRepo;
pub use user::UserRepo;

#[derive(Clone)]
pub struct DbRepo {
    pub event: EventRepo,
    pub recommendations: RecommendationRepo,
    pub social: SocialRepo,
    pub user: UserRepo,
    pub moderation: ModerationRepo,
    pub osint: OsintRepo,
    pub notification: NotificationRepo,
    pub media: MediaRepo,
}

impl DbRepo {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            event: EventRepo::new(pool.clone()),
            recommendations: RecommendationRepo::new(pool.clone()),
            social: SocialRepo::new(pool.clone()),
            user: UserRepo::new(pool.clone()),
            moderation: ModerationRepo::new(pool.clone()),
            osint: OsintRepo::new(pool.clone()),
            notification: NotificationRepo::new(pool.clone()),
            media: MediaRepo::new(pool.clone()),
        }
    }
}
