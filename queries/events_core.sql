-- name: get_events_filtered :many
-- Получение списка событий с фильтрами (поиск, листинг)
-- Возвращает: EventBrief (sqlx::FromRow)
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    c.title AS channel_name,
    es.start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.cover_url,
    e.price_min,
    e.price_max,
    e.content_rating::TEXT AS content_rating
FROM events e
JOIN channels c ON e.channel_id = c.channel_id
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
WHERE e.status = $1::event_status
  AND e.moderation_status = ANY(ARRAY['auto_approved', 'manual_approved']::moderation_status[])
  AND ($2::timestamptz IS NULL OR es.start_at >= $2)
  AND ($3::timestamptz IS NULL OR es.start_at <= $3)
  AND ($4::numeric IS NULL OR e.price_min <= $4)
  AND ($5::numeric IS NULL OR e.price_max >= $5)
  AND ($6::geometry IS NULL OR ST_DWithin(v.geom, $6, $7))
  AND ($8::content_rating IS NULL OR e.content_rating <= $8)
ORDER BY es.start_at ASC
LIMIT $9 OFFSET $10;

-- name: get_event_full_details :one
-- Детальная информация о событии (карточка)
-- Возвращает: EventBrief
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    c.title AS channel_name,
    es.start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.cover_url,
    e.price_min,
    e.price_max,
    e.content_rating::TEXT AS content_rating
FROM events e
JOIN channels c ON e.channel_id = c.channel_id
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
WHERE e.event_id = $1
  AND es.start_at = (SELECT MIN(start_at) FROM event_schedule WHERE event_id = $1)
  AND e.moderation_status = ANY(ARRAY['auto_approved', 'manual_approved']::moderation_status[]);

-- name: get_archive_events :many
-- Архив прошедших событий
-- Возвращает: SearchResp.items (EventBrief)
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    c.title AS channel_name,
    MAX(es.start_at) AS start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.cover_url,
    e.price_min,
    e.price_max,
    e.content_rating::TEXT AS content_rating
FROM events e
JOIN channels c ON e.channel_id = c.channel_id
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
WHERE e.status IN ('finished', 'archived')::event_status[]
  AND e.moderation_status = 'approved'::moderation_status
GROUP BY e.event_id, c.title, v.lat, v.lon, e.cover_url, e.price_min, e.price_max, e.content_rating
ORDER BY MAX(es.start_at) DESC
LIMIT $1 OFFSET $2;

-- name: get_trending_events :many
-- Трендовые события (город/глобальные)
-- Возвращает: SearchResp.items (EventBrief)
WITH event_signals AS (
    SELECT 
        el.event_id,
        COUNT(*) FILTER (WHERE el.action = 'attended') AS attended_count,
        COUNT(*) FILTER (WHERE el.action = 'interested') AS interested_count,
        COUNT(*) FILTER (WHERE el.action = 'viewed') AS viewed_count
    FROM user_event_log el
    WHERE el.created_at > NOW() - INTERVAL '7 days'
    GROUP BY el.event_id
)
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    c.title AS channel_name,
    es.start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.cover_url,
    e.price_min,
    e.price_max,
    e.content_rating::TEXT AS content_rating
FROM events e
JOIN channels c ON e.channel_id = c.channel_id
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
JOIN event_signals s ON e.event_id = s.event_id
WHERE e.status = 'upcoming'::event_status
  AND e.moderation_status = 'approved'::moderation_status
  AND ($1::TEXT IS NULL OR c.focus_city = $1)
ORDER BY 
    (s.attended_count * 3 + s.interested_count * 1)::float / NULLIF(s.viewed_count, 1) DESC,
    es.start_at ASC
LIMIT $2;

-- name: create_event_with_dedup :one
-- Создание события с проверкой дублей
-- Возвращает: EventId
INSERT INTO events (
    channel_id, venue_id, title, description, 
    content_rating, status, moderation_status, created_at
)
VALUES ($1, $2, $3, $4, $5::content_rating, $6::event_status, $7::moderation_status, NOW())
ON CONFLICT (channel_id, title, venue_id) 
DO UPDATE SET 
    description = EXCLUDED.description,
    content_rating = EXCLUDED.content_rating,
    updated_at = NOW()
RETURNING event_id;

-- name: attach_event_tag :exec
-- Привязка тега к событию
INSERT INTO eventstags (event_id, tag_id)
VALUES ($1, $2)
ON CONFLICT (event_id, tag_id) DO NOTHING;

-- name: is_channel_owner :one
-- Проверка прав владельца канала
SELECT EXISTS (
    SELECT 1 FROM channels 
    WHERE channel_id = $1 AND owner_id = $2
) AS is_owner;

-- name: sync_event_price_range :exec
-- Обновление price_min/max после изменения билетов
UPDATE events e
SET 
    price_min = sub.min_price,
    price_max = sub.max_price
FROM (
    SELECT 
        event_id,
        MIN(price_amount) AS min_price,
        MAX(price_amount) AS max_price
    FROM event_tickets
    WHERE event_id = $1 AND is_active = true
    GROUP BY event_id
) sub
WHERE e.event_id = sub.event_id;