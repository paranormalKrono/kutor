use teloxide::types::InputFile;
// rust_engine/src/app/server_bot/handlers.rs
use crate::app::server_bot::keyboards;
use crate::app::AppState;
use crate::types;
use crate::types::responses::*;
use std::convert::TryFrom;
use teloxide::{prelude::*, types::ParseMode};
use tracing::{error, instrument, warn};

// ===== /start =====
#[instrument(skip(bot, msg))]
pub async fn start_command(bot: Bot, msg: Message) -> ResponseResult<()> {
    let keyboard = keyboards::main_menu();

    bot.send_message(
        msg.chat.id,
        "👋 Привет! Я ваша персональная афиша.\n\nВыберите раздел:",
    )
    .reply_markup(keyboard)
    .await?;

    Ok(())
}

#[instrument(skip(bot, msg, deps))]
pub async fn locale_command(bot: Bot, msg: Message, deps: DependencyMap) -> ResponseResult<()> {
    let state = deps.get::<AppState>();

    // Получаем полный текст сообщения
    let text = msg.text().unwrap_or("");

    // Парсим: /locale en_US Europe/Moscow RUB
    let parts: Vec<&str> = text.split_whitespace().collect();

    if parts.len() < 3 {
        bot.send_message(
            msg.chat.id,
            "❌ Использование: `/locale <lang> <tz> [currency]`\n\n\
             Пример: `/locale en_US Europe/Moscow RUB`",
        )
        .parse_mode(ParseMode::Html)
        .await?;
        return Ok(());
    }

    let lang = parts[1].to_string();
    let tz = parts[2].to_string();
    let currency = parts.get(3).map(|s| s.to_string());

    // Валидация через существующий метод
    let req = crate::types::requests::LocaleReq {
        language_code: lang,
        timezone_iana: tz,
        currency_code: currency,
    };

    // Валидация (вызываем существующую логику)
    match validate_locale_req(&req) {
        Ok(_) => {
            // Конвертация Telegram UserId → UserId

            // Конвертация Telegram UserId → наш UserId
            let app_user_id = match msg
                .from
                .and_then(|u| types::ids::UserId::try_from(u.id).ok())
            {
                Some(uid) => uid,
                None => {
                    bot.send_message(msg.chat.id, "❌ Ошибка определения пользователя")
                        .await?;
                    return Ok(());
                }
            };

            // Вызов сервиса
            match state.services.user.update_locale(app_user_id, &req).await {
                Ok(_) => {
                    bot.send_message(msg.chat.id, "✅ Настройки сохранены")
                        .await?;
                }
                Err(e) => {
                    error!("Locale update failed: {}", e);
                    bot.send_message(msg.chat.id, "❌ Ошибка при сохранении")
                        .await?;
                }
            }
        }
        Err(e) => {
            bot.send_message(msg.chat.id, format!("❌ {}", e)).await?;
        }
    }

    Ok(())
}

// Отдельная функция валидации (если её нет)
fn validate_locale_req(
    req: &crate::types::requests::LocaleReq,
) -> Result<(), crate::app::app_error::AppError> {
    use crate::types::validators::*;

    validate_bcp47(&req.language_code)?;
    validate_iana_tz(&req.timezone_iana)?;
    if let Some(ref curr) = req.currency_code {
        validate_iso4217(curr)?;
    }

    Ok(())
}

// ===== Кнопки-текст: "🎭 Афиша", "⭐ Рекомендации" =====
#[instrument(skip(bot, msg))]
pub async fn text_button_handler(bot: Bot, msg: Message) -> ResponseResult<()> {
    let text = msg.text().unwrap_or("");

    match text {
        "🎭 Афиша" => {
            // Перенаправляем на поиск без фильтров
            bot.send_message(msg.chat.id, "🔍 Введите город для поиска:")
                .await?;
        }
        "⭐ Рекомендации" => {
            bot.send_message(msg.chat.id, "⭐ Загрузка рекомендаций...")
                .await?;
            // Здесь можно вызвать recommendations_command, но проще отправить инструкцию
            bot.send_message(msg.chat.id, "Используйте команду /recommendations")
                .await?;
        }
        _ => {}
    }

    Ok(())
}

// ===== UI: карточка события (с Url) =====
// Экранирование для MarkdownV2 (обязательно!)
fn escape_markdown_v2(text: &str) -> String {
    let chars = [
        '_', '*', '[', ']', '(', ')', '~', '`', '>', '#', '+', '-', '=', '|', '{', '}', '.', '!',
    ];
    let mut result = String::with_capacity(text.len() * 2);
    for c in text.chars() {
        if chars.contains(&c) {
            result.push('\\');
        }
        result.push(c);
    }
    result
}

#[instrument(skip(bot))]
pub async fn send_event_card(bot: Bot, chat_id: ChatId, event: &EventBrief) -> ResponseResult<()> {
    // Форматируем дату
    let date_str = event
        .start_at
        .with_timezone(
            &chrono_tz::UTC, // или берите из пользовательских настроек
        )
        .format("%d.%m.%Y в %H:%M");

    // Собираем текст с экранированием
    let title = escape_markdown_v2(&event.title);
    let venue = event
        .channel_name
        .as_deref()
        .map(escape_markdown_v2)
        .unwrap_or_else(|| "Место не указано".to_string());
    let price = match (&event.price_min, &event.price_max) {
        (Some(min), Some(max)) if min == max => format!("💰 {}", escape_markdown_v2(min)),
        (Some(min), Some(max)) => {
            format!("💰 {}–{}", escape_markdown_v2(min), escape_markdown_v2(max))
        }
        (Some(price), None) | (None, Some(price)) => format!("💰 {}", escape_markdown_v2(price)),
        (None, None) => "💰 Бесплатно / цена уточняется".into(),
    };

    let text = format!(
        "*{}*\n\
         \n\
         📍 {}\n\
         📅 {}\n\
         {}\n\
         \n\
         [Подробнее](https://kutor.app/event/{})",
        title,
        venue,
        date_str,
        price,
        event.event_id.0 // UUID в строковом виде
    );

    // Кнопки
    let ticket_url = event.cover_url.as_deref(); // или отдельное поле ticket_url, если есть
    let keyboard = keyboards::event_card(event.event_id, ticket_url);

    // Отправка с фото, если есть обложка
    if let Some(cover) = &event.cover_url {
        bot.send_photo(chat_id, InputFile::url(cover.parse().unwrap()))
            .caption(text)
            .parse_mode(ParseMode::MarkdownV2)
            .reply_markup(keyboard)
            .await?;
    } else {
        bot.send_message(chat_id, text)
            .parse_mode(ParseMode::MarkdownV2)
            .reply_markup(keyboard)
            .await?;
    }

    Ok(())
}

// rust_engine/src/app/server_bot/handlers.rs

// ===== /osint: начать процесс добавления источника =====
#[instrument(skip(bot, msg, deps))]
pub async fn osint(bot: Bot, msg: Message, deps: DependencyMap) -> ResponseResult<()> {
    let state = deps.get::<AppState>();

    // Проверяем, есть ли текст после команды (если пользователь сразу прислал URL)
    if let Some(url_text) = msg.text().and_then(|t| t.split_whitespace().nth(1)) {
        // Пользователь прислал: /osint https://example.com/event
        return handle_osint_url(bot, msg.clone(), &*state, url_text.to_string()).await;
    }

    // Иначе — просим прислать URL отдельным сообщением
    bot.send_message(
        msg.chat.id,
        "📡 Отправьте ссылку на событие для добавления в OSINT-очередь:\n\
         \n\
         Пример: `https://afisha.ru/concert/12345`",
    )
    .parse_mode(ParseMode::MarkdownV2)
    .await?;

    // Опционально: сохранить состояние, что ждём URL от этого chat_id
    // state.bot_state.set_awaiting_osint_url(msg.chat.id).await;

    Ok(())
}

// ===== Обработка присланного URL =====
async fn handle_osint_url(
    bot: Bot,
    msg: Message,
    state: &AppState,
    url: String,
) -> ResponseResult<()> {
    if !url.starts_with("http") {
        bot.send_message(msg.chat.id, "❌ *Ссылка должна начинаться с http/https*")
            .parse_mode(ParseMode::MarkdownV2)
            .await?;
        return Ok(());
    }

    let osint_req = crate::types::requests::OsintReq {
        source_url: url.clone(),
        priority: 5,
    };

    match state.services.osint.enqueue(&osint_req).await {
        Ok(_) => {
            let escaped_url = escape_markdown_v2(&url);
            bot.send_message(
                msg.chat.id,
                format!("✅ *Добавлено в очередь:* `{}`", escaped_url),
            )
            .parse_mode(ParseMode::MarkdownV2)
            .await?;
        }
        Err(e) => {
            error!("OSINT enqueue failed: {}", e);
            bot.send_message(msg.chat.id, "❌ *Ошибка при добавлении источника*")
                .parse_mode(ParseMode::MarkdownV2)
                .await?;
        }
    }

    Ok(())
}

// rust_engine/src/app/server_bot/handlers.rs

// ===== /trends: показать трендовые события =====
#[instrument(skip(bot, msg, deps))]
pub async fn trends(bot: Bot, msg: Message, deps: DependencyMap) -> ResponseResult<()> {
    let state = deps.get::<AppState>();

    // Конвертация Telegram UserId → наш UserId
    let app_user_id = msg
        .from
        .and_then(|u| types::ids::UserId::try_from(u.id).ok());

    let rec_req = types::requests::RecReq {
        user_id: app_user_id,
        channel_id: None,
        lat: None,
        lon: None,
        limit: 5,
        skip_cache: false,
    };

    let response = match state.services.recommendations.get_trending(&rec_req).await {
        Ok(resp) => resp, // SearchResp { items: Vec<EventBrief>, next_cursor: Option<String> }
        Err(e) => {
            error!("Trends fetch failed: {}", e);
            bot.send_message(msg.chat.id, "❌ *Не удалось загрузить тренды*")
                .parse_mode(ParseMode::MarkdownV2)
                .await?;
            return Ok(());
        }
    };

    if response.is_empty() {
        bot.send_message(
            msg.chat.id,
            "📭 *Пока нет трендовых событий*\\. Попробуйте позже\\.",
        )
        .parse_mode(ParseMode::MarkdownV2)
        .await?;
        return Ok(());
    }

    // Отправляем карточки
    for event in response {
        if let Err(e) = send_event_card(bot.clone(), msg.chat.id, &event).await {
            warn!("Failed to send event card: {}", e);
        }
        // Пауза, чтобы избежать flood control
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    Ok(())
}

// ===== Заглушка для callback_handler =====
#[instrument(skip(q, bot, _deps))]
pub async fn callback_handler(
    q: CallbackQuery,
    bot: Bot,
    _deps: DependencyMap,
) -> ResponseResult<()> {
    warn!("Unhandled callback: {:?}", q.data);

    // Опционально: ответить на callback, чтобы убрать "часики" у пользователя
    bot.answer_callback_query(q.id)
        .text("⏳ Функция в разработке")
        .await?;

    Ok(())
}
