-- name: upsert_user_locale :one
-- Обновление локали пользователя (BCP-47, IANA, ISO 4217)
-- Возвращает: (language_code, timezone_iana, currency_code)
INSERT INTO user_locale_settings (user_id, language_code, timezone_iana, currency_code)
VALUES ($1, $2, $3, $4)
ON CONFLICT (user_id) 
DO UPDATE SET 
    language_code = EXCLUDED.language_code,
    timezone_iana = EXCLUDED.timezone_iana,
    currency_code = EXCLUDED.currency_code,
    updated_at = NOW()
RETURNING language_code, timezone_iana, currency_code;

-- name: get_user_subscriptions :many
-- Список подписок пользователя с метаданными каналов
-- Возвращает: Vec<SubscriptionItem>
SELECT 
    s.channel_id,
    c.title AS channel_title,
    s.subscribed_at
FROM user_channel_subscriptions s
JOIN channels c ON s.channel_id = c.channel_id
WHERE s.user_id = $1
  AND s.notified = true
ORDER BY s.subscribed_at DESC;

-- name: subscribe_to_channel :exec
-- Подписка на канал (idempotent)
-- Возвращает: ()
INSERT INTO user_channel_subscriptions (user_id, channel_id, notified)
VALUES ($1, $2, true)
ON CONFLICT (user_id, channel_id) DO NOTHING;

-- name: unsubscribe_from_channel :exec
-- Отписка от канала
-- Возвращает: ()
DELETE FROM user_channel_subscriptions
WHERE user_id = $1 AND channel_id = $2;

-- name: get_moderation_queue :many
-- Очередь на модерацию (комментарии + события)
-- Возвращает: Vec<ModerationItem>
SELECT 
    'comment'::entity_type AS entity_type,
    c.comment_id AS entity_id,
    c.content AS title,
    c.author_id AS submitted_by,
    c.created_at AS submitted_at,
    c.moderation_status::TEXT AS current_status,
    NULL::TEXT AS reason
FROM comments c
WHERE c.moderation_status = 'pending'::moderation_status
  AND c.deleted_at IS NULL

UNION ALL

SELECT 
    'event'::entity_type AS entity_type,
    e.event_id AS entity_id,
    e.title AS title,
    NULL::BIGINT AS submitted_by,
    e.created_at AS submitted_at,
    e.moderation_status::TEXT AS current_status,
    NULL::TEXT AS reason
FROM events e
WHERE e.moderation_status = 'pending'::moderation_status

ORDER BY submitted_at ASC
LIMIT $1 OFFSET $2;

-- name: apply_moderation_decision :exec
-- Применение решения модератора (атомарно: лог + статус)
-- Возвращает: ()
WITH log_entry AS (
    INSERT INTO moderation_logs (
        entity_type, entity_id, previous_status, new_status, 
        moderator_id, reason, created_at
    )
    VALUES ($1::entity_type, $2, $3::moderation_status, $4::moderation_status, $5, $6, NOW())
    RETURNING log_id
)
UPDATE comments 
SET 
    moderation_status = $4::moderation_status,
    moderated_at = NOW()
WHERE comment_id = $2 
  AND entity_type = 'comment'::entity_type;
-- Примечание: для events/media добавить аналогичные UPDATE в приложении

-- name: enqueue_osint_item :one
-- Добавление источника в OSINT-очередь (дедупликация по URL)
-- Возвращает: queue_id
INSERT INTO osintqueue (source_url, raw_data, status, priority)
VALUES ($1, $2::jsonb, 'pending'::osint_status, $3)
ON CONFLICT (source_url) 
DO UPDATE SET 
    priority = GREATEST(osintqueue.priority, EXCLUDED.priority),
    created_at = NOW()
RETURNING queue_id;

-- name: schedule_notification :one
-- Планирование уведомления
-- Возвращает: notif_id
INSERT INTO notifications (user_id, type, payload, scheduled_at, status)
VALUES ($1, $2, $3::jsonb, $4, 'pending'::notif_status)
RETURNING notif_id;

-- name: get_pending_notifications :many
-- Получение уведомлений, готовых к отправке
-- Возвращает: Vec<(notif_id, user_id, type, payload)>
SELECT notif_id, user_id, type, payload
FROM notifications
WHERE status = 'pending'::notif_status
  AND scheduled_at <= NOW()
ORDER BY scheduled_at ASC
LIMIT $1;

-- name: mark_notification_sent :exec
-- Обновление статуса уведомления после отправки
-- Возвращает: ()
UPDATE notifications
SET 
    status = CASE WHEN $2 THEN 'sent'::notif_status ELSE 'failed'::notif_status END,
    processed_at = NOW()
WHERE notif_id = $1;