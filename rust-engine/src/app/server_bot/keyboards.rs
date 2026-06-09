// rust_engine/src/app/server_bot/keyboards.rs
use crate::types::ids::EventId;
use teloxide::types::{
    InlineKeyboardButton, InlineKeyboardMarkup, KeyboardButton, KeyboardMarkup, ReplyMarkup,
};

pub fn main_menu() -> ReplyMarkup {
    let keyboard = KeyboardMarkup::new(vec![
        vec![KeyboardButton::new("⭐ Рекомендации")],
        vec![
            KeyboardButton::new("📁 OSINT"),
            KeyboardButton::new("⚙️ Настройки"),
        ],
    ])
    .resize_keyboard()
    .one_time_keyboard();

    ReplyMarkup::Keyboard(keyboard)
}

pub fn event_card(event_id: EventId, ticket_url: Option<&str>) -> ReplyMarkup {
    let mut rows = Vec::new();

    if let Some(url) = ticket_url {
        rows.push(vec![InlineKeyboardButton::url(
            "🎫 Купить билет",
            url.parse().unwrap(),
        )]);
    }

    rows.push(vec![InlineKeyboardButton::callback(
        "✅ Я был",
        format!("attend:{}", event_id.0),
    )]);

    ReplyMarkup::InlineKeyboard(InlineKeyboardMarkup::new(rows))
}
