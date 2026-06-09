-- name: get_thread_comments_recursive :many
-- Древовидные комментарии с рекурсией
-- Возвращает: Vec<CommentItem>
WITH RECURSIVE thread AS (
    -- Корневые комментарии
    SELECT 
        c.comment_id,
        c.author_id,
        u.handle AS author_handle,
        c.parent_id,
        c.content,
        c.depth,
        c.created_at,
        0 AS replies_count
    FROM comments c
    LEFT JOIN users u ON c.author_id = u.user_id
    WHERE c.event_id = $1 
      AND c.parent_id IS NULL
      AND c.moderation_status = 'approved'::moderation_status
      AND c.deleted_at IS NULL
    
    UNION ALL
    
    -- Рекурсивная часть: дети
    SELECT 
        c.comment_id,
        c.author_id,
        u.handle AS author_handle,
        c.parent_id,
        c.content,
        c.depth,
        c.created_at,
        0 AS replies_count
    FROM comments c
    LEFT JOIN users u ON c.author_id = u.user_id
    JOIN thread t ON c.parent_id = t.comment_id
    WHERE c.depth < $2
      AND c.moderation_status = 'approved'::moderation_status
      AND c.deleted_at IS NULL
)
SELECT * FROM thread
ORDER BY created_at ASC
LIMIT $3 OFFSET $4;

-- name: submit_review_with_context :exec
-- Отправка отзыва (pre/post) с обновлением лога
-- Возвращает: ()
INSERT INTO reviews (user_id, event_id, type, rating, text, created_at)
VALUES ($1, $2, $3::review_type, $4, $5, NOW())
ON CONFLICT (user_id, event_id, type) 
DO UPDATE SET 
    rating = EXCLUDED.rating,
    text = EXCLUDED.text,
    created_at = EXCLUDED.created_at;

-- name: log_user_action_atomic :exec
-- Атомарное логирование действия (вызов функции)
-- Возвращает: ()
SELECT log_user_action($1, $2, $3, $4::action_type, $5);

-- name: get_entity_media_sorted :many
-- Галерея медиа с сортировкой по реакциям
-- Возвращает: Vec<MediaItem>
SELECT 
    ma.asset_id,
    ma.cdn_url,
    ma.media_type::TEXT AS media_type,
    ma.width,
    ma.height,
    ma.duration_sec,
    ma.reaction_score,
    ma.created_at
FROM media_assets ma
WHERE ma.entity_type = $1::entity_type
  AND ma.entity_id = $2
  AND ($3::media_type IS NULL OR ma.media_type = $3::media_type)
ORDER BY ma.reaction_score DESC, ma.created_at DESC
LIMIT $4 OFFSET $5;

-- name: upsert_media_reaction :exec
-- Лайк/дизлайк на медиа (idempotent)
-- Возвращает: ()
INSERT INTO media_reactions (media_id, user_id, type, created_at)
VALUES ($1, $2, $3::media_reaction, NOW())
ON CONFLICT (media_id, user_id) 
DO UPDATE SET 
    type = EXCLUDED.type,
    created_at = EXCLUDED.created_at;

-- name: recalculate_media_score :exec
-- Пересчёт reaction_score после изменения реакций
-- Возвращает: ()
UPDATE media_assets ma
SET reaction_score = sub.net_score
FROM (
    SELECT 
        media_id,
        COUNT(CASE WHEN type = 'like' THEN 1 END) - 
        COUNT(CASE WHEN type = 'dislike' THEN 1 END) AS net_score
    FROM media_reactions
    WHERE media_id = $1
    GROUP BY media_id
) sub
WHERE ma.asset_id = sub.media_id;