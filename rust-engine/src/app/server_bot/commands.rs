// rust_engine/src/types/commands.rs
use serde::Deserialize;
use teloxide::utils::command::BotCommands;

#[derive(BotCommands, Clone, Debug, Deserialize)]
#[command(rename_rule = "lowercase")]
pub enum BotCommand {
    #[command(description = "⭐ Тренды")]
    Trends,

    #[command(description = "OSINT")]
    Osint,

    #[command(description = "⚙️ Настройки: /locale <lang> <tz> [currency]")]
    Locale,
}
