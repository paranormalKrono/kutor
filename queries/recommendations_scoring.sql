-- name: get_excluded_event_ids :many
-- Исключение посещённых/пропущенных событий для пользователя
-- Возвращает: Vec<EventId>
SELECT DISTINCT event_id
FROM user_event_log
WHERE user_id = $1
  AND action = ANY(ARRAY['attended', 'skipped', 'disliked']::action_type[]);

-- name: get_user_preference_tags :many
-- Предпочтительные теги пользователя (для скоринга)
-- Возвращает: Vec<TagId>
SELECT DISTINCT et.tag_id
FROM user_event_log uel
JOIN eventstags et ON uel.event_id = et.event_id
WHERE uel.user_id = $1
  AND uel.action IN ('interested', 'attended')
  AND uel.created_at > NOW() - INTERVAL '90 days';

-- name: get_candidate_events :many
-- Базовый пул кандидатов для Rust-скоринга
-- Возвращает: RecResp (без score, он считается в Rust)
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    es.start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.content_rating::TEXT AS content_rating,
    -- Сырые сигналы для Rust: теги, гео, репутация канала
    ARRAY_AGG(DISTINCT et.tag_id) FILTER (WHERE et.tag_id IS NOT NULL) AS tag_ids,
    c.is_verified,
    COALESCE(ma.reaction_score, 0) AS media_score
FROM events e
JOIN channels c ON e.channel_id = c.channel_id
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
LEFT JOIN eventstags et ON e.event_id = et.event_id
LEFT JOIN media_assets ma ON ma.entity_type = 'event' AND ma.entity_id = e.event_id
WHERE e.status = 'upcoming'::event_status
  AND e.moderation_status = 'approved'::moderation_status
  AND e.event_id NOT IN (
      SELECT event_id FROM get_excluded_event_ids($1)
  )
  AND ($2::geometry IS NULL OR ST_DWithin(v.geom, $2, $3))
  AND ($4::content_rating IS NULL OR e.content_rating <= $4)
GROUP BY e.event_id, c.is_verified, ma.reaction_score, es.start_at, v.lat, v.lon
ORDER BY es.start_at ASC
LIMIT $5;

-- name: get_trending_fallback :many
-- Fallback при пустой персонализации (анонимы, cold-start)
-- Возвращает: Vec<RecResp>
SELECT 
    e.event_id,
    e.title,
    e.channel_id,
    es.start_at,
    v.lat AS venue_lat,
    v.lon AS venue_lon,
    e.content_rating::TEXT AS content_rating,
    -- Сигнал: взвешенная активность за 7 дней
    (COUNT(*) FILTER (WHERE uel.action = 'attended') * 3 +
     COUNT(*) FILTER (WHERE uel.action = 'interested') * 1)::float / 
     NULLIF(COUNT(*) FILTER (WHERE uel.action = 'viewed'), 1) AS score
FROM events e
JOIN event_schedule es ON e.event_id = es.event_id
LEFT JOIN venues v ON e.venue_id = v.venue_id
LEFT JOIN user_event_log uel ON e.event_id = uel.event_id
WHERE e.status = 'upcoming'::event_status
  AND e.moderation_status = 'approved'::moderation_status
  AND uel.created_at > NOW() - INTERVAL '7 days'
  AND ($1::TEXT IS NULL OR v.city = $1)
GROUP BY e.event_id, es.start_at, v.lat, v.lon
HAVING COUNT(*) >= 5 -- Минимальный порог значимости
ORDER BY score DESC, es.start_at ASC
LIMIT $2;

-- name: get_channel_reputation :one
-- Динамический вес канала для скоринга
-- Возвращает: f64 (engagement_rate)
SELECT 
    COALESCE(
        (COUNT(DISTINCT CASE WHEN uel.action IN ('interested', 'attended') THEN uel.log_id END)::float /
         NULLIF(COUNT(DISTINCT CASE WHEN uel.action = 'viewed' THEN uel.log_id END), 0)),
        0.0
    ) AS engagement_rate
FROM user_event_log uel
JOIN events e ON uel.event_id = e.event_id
WHERE e.channel_id = $1
  AND uel.created_at > NOW() - INTERVAL '30 days';