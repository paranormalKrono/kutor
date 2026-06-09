-- name: fetch_osint_pending :many
SELECT 
    queue_id, source_url, raw_data, status, priority, created_at
FROM osintqueue
WHERE status = 'pending'::osint_status
ORDER BY priority DESC, created_at ASC
LIMIT $1;

-- name: mark_osint_processed :exec
UPDATE osintqueue
SET status = 'completed'::osint_status, processed_at = NOW()
WHERE queue_id = $1;

-- name: mark_osint_failed :exec
UPDATE osintqueue
SET status = 'failed'::osint_status, error_message = $2, processed_at = NOW()
WHERE queue_id = $1;

-- name: enqueue_osint_item :one
INSERT INTO osintqueue (source_url, raw_data, status, priority)
VALUES ($1, $2::jsonb, 'pending'::osint_status, $3)
ON CONFLICT (source_url) 
DO UPDATE SET 
    priority = GREATEST(osintqueue.priority, EXCLUDED.priority),
    created_at = NOW()
RETURNING queue_id;

-- name: check_osint_duplicate :one
SELECT EXISTS (
    SELECT 1 FROM osintqueue 
    WHERE source_url = $1 AND status IN ('pending', 'processing')
) AS exists;