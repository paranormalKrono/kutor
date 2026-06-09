// rust_engine/src/types.rs
/// Макрос для генерации строго типизированных ID
macro_rules! define_id {
    ($name:ident) => {
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
            sqlx::Type,
            serde::Serialize,
            serde::Deserialize,
        )]
        #[sqlx(transparent)] // маппинг в BIGINT без обёрток в запросах
        #[serde(transparent)] // сериализация в JSON как число, а не массив [123]
        pub struct $name(pub i64);

        impl $name {
            /// Генерирует ключ кэша: "{prefix}:{id}"
            /// Пример: event_id.cache_key("event:detail") → "event:detail:123"
            pub fn cache_key(self, prefix: &str) -> String {
                format!("{}:{}", prefix, self.0)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<i64> for $name {
            fn from(v: i64) -> Self {
                Self(v)
            }
        }

        impl From<$name> for i64 {
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl std::str::FromStr for $name {
            type Err = std::num::ParseIntError;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.parse::<i64>().map($name)
            }
        }
    };
}

// Сущности платформы
define_id!(UserId);
define_id!(ChannelId);
define_id!(VenueId);
define_id!(EventId);
define_id!(ScheduleId);
define_id!(TagId);
define_id!(CommentId);
define_id!(MediaId);
define_id!(LogId);
define_id!(ReviewId);
define_id!(QueueId);
define_id!(NotifId);
define_id!(StatusId);

impl TryFrom<teloxide::types::UserId> for UserId {
    type Error = crate::app::app_error::AppError;

    fn try_from(tg_id: teloxide::types::UserId) -> Result<Self, Self::Error> {
        // Telegram UserId — u64, ваш — i64. Проверяем переполнение.
        i64::try_from(tg_id.0).map(UserId).map_err(|_| {
            crate::app::app_error::AppError::Validation("Telegram user ID out of range".into())
        })
    }
}

impl From<UserId> for teloxide::types::UserId {
    fn from(uid: UserId) -> Self {
        // Обратная конвертация: i64 → u64 (без проверки, т.к. Telegram ID всегда положительный)
        teloxide::types::UserId(uid.0 as u64)
    }
}

impl UserId {
    /// Системный пользователь-бот для OSINT
    pub const OSINT_SOURCE: Self = Self(-999);
    pub const ADMIN_SOURCE: Self = Self(-998);
}

impl ChannelId {
    /// Системный канал для авто-импортированных событий
    pub const ADMIN_SOURCE: Self = Self(-999);
    pub const OSINT_SOURCE: Self = Self(-998);
}
