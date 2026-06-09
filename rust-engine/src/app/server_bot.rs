// rust_engine/src/app/server_bot.rs
use teloxide::{dispatching::UpdateFilterExt, prelude::*};
use tracing::{info, instrument};

use crate::app::{
    app_error::{AppError, AppResult},
    server_bot::commands::BotCommand,
    utils::shutdown_signal,
    AppState,
};

pub mod commands;
pub mod handlers;
pub mod keyboards;

#[instrument(skip(state))]
pub async fn run(state: AppState) -> AppResult<()> {
    info!("🤖 Starting Telegram bot...");

    let bot = Bot::from_env();

    // Проверка токена
    let me = bot
        .get_me()
        .await
        .map_err(|e| AppError::External(format!("Bot auth failed: {}", e)))?;

    info!(
        "🤖 Bot: @{}",
        me.username.as_deref().unwrap_or("no_username")
    );

    // DependencyMap для инъекции AppState
    let deps = {
        let mut m = DependencyMap::new();
        m.insert(state);
        m
    };

    // Диспетчер с современным API
    let dispatcher = dptree::entry()
        .branch(
            Update::filter_message()
                .filter_command::<BotCommand>()
                .endpoint(
                    |cmd: BotCommand, bot: Bot, msg: Message, deps: DependencyMap| async move {
                        match cmd {
                            BotCommand::Trends => handlers::trends(bot, msg, deps).await,
                            BotCommand::Locale => handlers::locale_command(bot, msg, deps).await, // ← без cmd.into_locale_req()
                            BotCommand::Osint => handlers::osint(bot, msg, deps).await,
                        }
                    },
                ),
        )
        // === Кнопки-текст (🎭 Афиша, ⭐ Рекомендации) ===
        .branch(
            Update::filter_message()
                .filter(|msg: Message| {
                    msg.text()
                        .map(|t| matches!(t, "🎭 Афиша" | "⭐ Рекомендации"))
                        .unwrap_or(false)
                })
                .endpoint(handlers::text_button_handler),
        )
        // === Inline-кнопки (callback) ===
        .branch(Update::filter_callback_query().endpoint(
            |q: CallbackQuery, bot: Bot, deps: DependencyMap| async move {
                handlers::callback_handler(q, bot, deps).await
            },
        ))
        // === Fallback: неизвестные сообщения ===
        .branch(
            Update::filter_message().endpoint(|msg: Message, bot: Bot| async move {
                bot.send_message(msg.chat.id, "❓ Неизвестная команда. Используйте /start")
                    .await?;
                Ok(())
            }),
        );

    // Запуск с обработкой сигналов
    let shutdown = shutdown_signal();

    let mut dispatcher_builded = Dispatcher::builder(bot.clone(), dispatcher)
        .dependencies(deps)
        .enable_ctrlc_handler()
        .build();

    tokio::select! {
        _ = dispatcher_builded.dispatch() => {
            info!("🛑 Bot dispatcher finished");
        }
        _ = shutdown => {
            info!("🛑 Bot shutdown signal received");
        }
    }

    Ok(())
}
