/// Макрос для генерации строго типизированных ID
/// #[sqlx(transparent)] -> маппинг в BIGINT без обёрток в запросах
/// #[serde(transparent)] -> сериализация в JSON как число, а не массив [123]
// rust_engine/src/types.rs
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
        #[sqlx(transparent)]
        #[serde(transparent)]
        pub struct $name(pub i64);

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
define_id!(StatusId); // 1-5 для enum-маппинга, если нужен явный контроль
