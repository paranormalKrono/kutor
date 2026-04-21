use serde::{Deserialize, Serialize};
use sqlx::Type;

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "event_status", rename_all = "snake_case")]
pub enum EventStatus {
    #[default]
    Draft,
    Published,
    Recurring,
    Archived,
    Cancelled,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "content_rating", rename_all = "snake_case")]
pub enum ContentRating {
    #[default]
    G,
    Pg,
    Pg13,
    R,
    Nc17,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "moderation_status", rename_all = "snake_case")]
pub enum ModerationStatus {
    #[default]
    Pending,
    AutoApproved,
    ManualApproved,
    Rejected,
    ShadowBanned,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "action_type", rename_all = "snake_case")]
pub enum ActionType {
    #[default]
    Viewed,
    Interested,
    Attended,
    Skipped,
    Disliked,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "review_type", rename_all = "snake_case")]
pub enum ReviewType {
    #[default]
    Pre,
    Post,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "media_type", rename_all = "snake_case")]
pub enum MediaType {
    #[default]
    Image,
    Video,
    Audio,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "media_reaction", rename_all = "snake_case")]
pub enum MediaReaction {
    #[default]
    Like,
    Dislike,
    Report,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "entity_type", rename_all = "snake_case")]
pub enum EntityType {
    #[default]
    Event,
    Channel,
    Comment,
    Media,
    Venue,
    User,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "notification_channel", rename_all = "snake_case")]
pub enum NotificationChannel {
    #[default]
    Push,
    Email,
    Sms,
    InApp,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "notification_frequency", rename_all = "snake_case")]
pub enum NotificationFrequency {
    #[default]
    Instant,
    Daily,
    Weekly,
    Never,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "osint_status", rename_all = "snake_case")]
pub enum OsintStatus {
    #[default]
    Pending,
    Validated,
    Rejected,
    Published,
}

#[derive(Debug, Default, Clone, Type, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[sqlx(type_name = "notif_status", rename_all = "snake_case")]
pub enum NotifStatus {
    #[default]
    Pending,
    Sent,
    Failed,
    Read,
}

#[derive(Debug, Clone, Deserialize)]
pub enum ModerationAction {
    #[serde(rename = "approve")]
    Approve,
    #[serde(rename = "reject")]
    Reject,
    #[serde(rename = "request_changes")]
    RequestChanges,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    Reminder24h,
    Reminder2h,
    NewMatchingEvent,
    ReplyInThread,
    StatusChanged,
    Custom,
}
