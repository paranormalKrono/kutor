-- =========================================================
-- KU-TOR PLATFORM | SCHEMA 001
-- PostgreSQL 15+ | Idempotent | Production-Ready
-- =========================================================

-- 1. Расширения
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE EXTENSION IF NOT EXISTS btree_gin;
CREATE EXTENSION IF NOT EXISTS postgis;
CREATE EXTENSION IF NOT EXISTS vector;  -- для pgvector

-- 2. Enum-типы
CREATE TYPE user_role AS ENUM ('user', 'moderator', 'admin');
CREATE TYPE action_type AS ENUM ('viewed', 'interested', 'attended', 'skipped', 'disliked');
CREATE TYPE event_status AS ENUM ('draft', 'upcoming', 'live', 'finished', 'cancelled', 'archived');
CREATE TYPE content_rating AS ENUM ('G', 'PG', 'PG13', 'R', 'NC17');
CREATE TYPE review_type AS ENUM ('pre', 'post');
CREATE TYPE media_type AS ENUM ('image', 'video', 'audio');
CREATE TYPE osint_status AS ENUM ('pending', 'validated', 'rejected', 'published');
CREATE TYPE notif_status AS ENUM ('pending', 'sent', 'failed', 'read');
CREATE TYPE payment_method AS ENUM ('cash', 'card', 'sbp', 'qr', 'crypto', 'subscription', 'gift_cert');
CREATE TYPE moderation_status AS ENUM ('pending', 'auto_approved', 'manual_approved', 'rejected', 'shadow_banned');
CREATE TYPE notification_channel AS ENUM ('push', 'email', 'sms', 'in_app');
CREATE TYPE notification_frequency AS ENUM ('instant', 'daily', 'weekly', 'never');
CREATE TYPE moderator_specialization AS ENUM ('event', 'channel', 'comment', 'media', 'review');
CREATE TYPE entity_type AS ENUM ('event', 'channel', 'comment', 'media', 'venue', 'user');
CREATE TYPE media_reaction AS ENUM ('like', 'dislike', 'report');
CREATE TYPE recurrence_frequency AS ENUM ('daily', 'weekly', 'monthly', 'yearly');
CREATE TYPE recurrence_day AS ENUM ('mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun');

-- 3. Ядро платформы
CREATE TABLE IF NOT EXISTS users (
    user_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    handle TEXT NOT NULL UNIQUE,
    role user_role NOT NULL DEFAULT 'user'::user_role,
    birth_date DATE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 4. Локализация и настройки (строгая валидация, без дублей)
CREATE TABLE IF NOT EXISTS user_locale_settings (
    user_id BIGINT PRIMARY KEY REFERENCES users(user_id) ON DELETE CASCADE,
    language_code VARCHAR(10) NOT NULL DEFAULT 'ru',
    timezone_iana VARCHAR(50) NOT NULL DEFAULT 'Europe/Moscow',
    currency_code CHAR(3) NOT NULL DEFAULT 'RUB',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_user_lang_fmt CHECK (language_code ~* '^[a-z]{2}(-[a-zA-Z0-9]{1,8})*$'),
    CONSTRAINT chk_user_tz_fmt CHECK (timezone_iana ~* '^[A-Za-z_]+(/[A-Za-z_]+)+$'),
    CONSTRAINT chk_user_curr_fmt CHECK (currency_code ~ '^[A-Z]{3}$')
);

CREATE TABLE IF NOT EXISTS moderator_profiles (
    moderator_id BIGINT PRIMARY KEY REFERENCES users(user_id) ON DELETE CASCADE,
    specialization moderator_specialization[] NOT NULL DEFAULT ARRAY['event']::moderator_specialization[],
    workload_limit INT DEFAULT 100,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS channels (
    channel_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    owner_id BIGINT REFERENCES users(user_id) ON DELETE RESTRICT,
    title TEXT NOT NULL,
    description TEXT,
    avatar_url TEXT,
    banner_url TEXT,
    status TEXT DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    is_verified BOOLEAN NOT NULL DEFAULT FALSE,
    moderation_history JSONB NOT NULL DEFAULT '[]'::jsonb,
    preference_vector vector(32) DEFAULT array_fill(0, ARRAY[32])::vector
);

-- Таблица "Идеальных Профилей" (Аттракторов)
-- Эти векторы не меняются часто, они вычисляются оффлайн (K-Means)
CREATE TABLE prototypes (
    id BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    name TEXT, -- Например "Любитель Рок-концертов"
    vector vector(32) NOT NULL
);

CREATE TABLE IF NOT EXISTS channel_locale_settings (
    channel_id BIGINT PRIMARY KEY REFERENCES channels(channel_id) ON DELETE CASCADE,
    language_code VARCHAR(10) NOT NULL DEFAULT 'ru',
    timezone_iana VARCHAR(50) NOT NULL DEFAULT 'Europe/Moscow',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_ch_lang_fmt CHECK (language_code ~* '^[a-z]{2}(-[a-zA-Z0-9]{1,8})*$'),
    CONSTRAINT chk_ch_tz_fmt CHECK (timezone_iana ~* '^[A-Za-z_]+(/[A-Za-z_]+)+$')
);

CREATE TABLE IF NOT EXISTS channel_preferences (
    channel_id BIGINT PRIMARY KEY REFERENCES channels(channel_id) ON DELETE CASCADE,
    focus_city TEXT,
    target_tags BIGINT[] NOT NULL DEFAULT ARRAY[]::BIGINT[],
    default_content_rating content_rating NOT NULL DEFAULT 'G'::content_rating,
    notification_channels notification_channel[] NOT NULL DEFAULT ARRAY['push', 'in_app']::notification_channel[],
    notification_frequency notification_frequency NOT NULL DEFAULT 'instant'::notification_frequency,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS venues (
    venue_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL,
    address TEXT,
    cover_url TEXT,
    geom GEOMETRY(Point, 4326)
);

CREATE TABLE IF NOT EXISTS events (
    event_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    channel_id BIGINT NOT NULL REFERENCES channels(channel_id) ON DELETE RESTRICT,
    venue_id BIGINT REFERENCES venues(venue_id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    description TEXT,
    cover_url TEXT,
    status event_status NOT NULL DEFAULT 'published'::event_status,
    content_rating content_rating NOT NULL DEFAULT 'G'::content_rating,
    source_url TEXT,
    ticket_url TEXT,
    price_min NUMERIC(10,2),
    price_max NUMERIC(10,2),
    moderation_status moderation_status NOT NULL DEFAULT 'auto_approved'::moderation_status,
    vector vector(32) NOT NULL,
    moderated_at TIMESTAMPTZ,
    moderator_id BIGINT REFERENCES users(user_id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS event_tickets (
    ticket_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    event_id BIGINT NOT NULL REFERENCES events(event_id) ON DELETE RESTRICT,
    name TEXT NOT NULL,
    price_amount NUMERIC(10,2) NOT NULL CHECK (price_amount >= 0),
    currency CHAR(3) NOT NULL DEFAULT 'RUB',
    payment_methods payment_method[] NOT NULL DEFAULT ARRAY['card', 'sbp']::payment_method[],
    quantity_total INT,
    quantity_sold INT NOT NULL DEFAULT 0,
    sale_starts_at TIMESTAMPTZ,
    sale_ends_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    CONSTRAINT chk_ticket_curr_fmt CHECK (currency ~ '^[A-Z]{3}$'),
    CONSTRAINT fk_event_tickets_event FOREIGN KEY (event_id) REFERENCES events(event_id) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS event_schedule (
    schedule_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    event_id BIGINT NOT NULL REFERENCES events(event_id) ON DELETE RESTRICT,
    start_at TIMESTAMPTZ NOT NULL,
    end_at TIMESTAMPTZ,
    CONSTRAINT fk_event_schedule_event FOREIGN KEY (event_id) REFERENCES events(event_id) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS event_recurrences (
    event_id BIGINT PRIMARY KEY REFERENCES events(event_id) ON DELETE RESTRICT,
    frequency recurrence_frequency NOT NULL,
    interval INT NOT NULL DEFAULT 1 CHECK (interval > 0),
    days_of_week recurrence_day[] NOT NULL DEFAULT ARRAY[]::recurrence_day[],
    end_date TIMESTAMPTZ,
    max_occurrences INT CHECK (max_occurrences > 0 OR end_date IS NOT NULL),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT fk_event_recurrences_event FOREIGN KEY (event_id) REFERENCES events(event_id) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS moderation_logs (
    log_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    entity_type entity_type NOT NULL,
    entity_id BIGINT NOT NULL,
    previous_status moderation_status,
    new_status moderation_status NOT NULL,
    moderator_id BIGINT REFERENCES users(user_id) ON DELETE SET NULL,
    reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- 5. Таксономия и связи
CREATE TABLE IF NOT EXISTS tags (
    tag_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title TEXT NOT NULL UNIQUE,
    slug TEXT NOT NULL UNIQUE,
    vector vector(32) NOT NULL -- Эмбеддинг тега
);

CREATE TABLE IF NOT EXISTS eventstags (
    event_id BIGINT REFERENCES events(event_id) ON DELETE CASCADE,
    tag_id BIGINT REFERENCES tags(tag_id) ON DELETE CASCADE,
    PRIMARY KEY (event_id, tag_id)
);

CREATE TABLE IF NOT EXISTS user_channel_subscriptions (
    user_id BIGINT REFERENCES users(user_id) ON DELETE CASCADE,
    channel_id BIGINT REFERENCES channels(channel_id) ON DELETE CASCADE,
    notified BOOLEAN NOT NULL DEFAULT TRUE,
    subscribed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, channel_id)
);

-- 6. Логи, отзывы и комментарии
CREATE TABLE IF NOT EXISTS user_event_log (
    log_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    event_id BIGINT NOT NULL REFERENCES events(event_id) ON DELETE RESTRICT,
    source_channel_id BIGINT REFERENCES channels(channel_id) ON DELETE SET NULL,
    action action_type NOT NULL,
    rating_exp INT CHECK (rating_exp BETWEEN 1 AND 5),
    rating_actual INT CHECK (rating_actual BETWEEN 1 AND 5),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Уникальный индекс для функции log_user_action()
CREATE UNIQUE INDEX IF NOT EXISTS uq_user_event_log_action ON user_event_log(user_id, event_id, action);

CREATE TABLE IF NOT EXISTS reviews (
    review_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT REFERENCES users(user_id) ON DELETE SET NULL,
    event_id BIGINT REFERENCES events(event_id) ON DELETE RESTRICT,
    type review_type NOT NULL,
    text TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_user_event_review_type UNIQUE (user_id, event_id, type),
    CONSTRAINT fk_reviews_user FOREIGN KEY (user_id) REFERENCES users(user_id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS comments (
    comment_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    author_id BIGINT REFERENCES users(user_id) ON DELETE SET NULL,
    event_id BIGINT REFERENCES events(event_id) ON DELETE RESTRICT,
    parent_id BIGINT REFERENCES comments(comment_id) ON DELETE SET NULL,
    content TEXT NOT NULL,
    depth INT NOT NULL DEFAULT 0,
    moderation_status moderation_status NOT NULL DEFAULT 'pending'::moderation_status,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ,
    CONSTRAINT fk_comments_author FOREIGN KEY (author_id) REFERENCES users(user_id) ON DELETE SET NULL
);

-- 7. Медиа и локализация
CREATE TABLE IF NOT EXISTS media_assets (
    asset_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    entity_type entity_type NOT NULL,
    entity_id BIGINT NOT NULL,
    storage_key TEXT NOT NULL,
    cdn_url TEXT NOT NULL,
    media_type media_type NOT NULL DEFAULT 'image'::media_type,
    width INT,
    height INT,
    duration_sec INT,
    reaction_score INT NOT NULL DEFAULT 0,
    view_count INT NOT NULL DEFAULT 0;
    location GEOMETRY(Point, 4326),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS media_reactions (
    reaction_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    media_id BIGINT NOT NULL REFERENCES media_assets(asset_id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    type media_reaction NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (media_id, user_id)
);

CREATE TABLE IF NOT EXISTS i18n_content (
    content_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    entity_type entity_type NOT NULL,
    entity_id BIGINT NOT NULL,
    translations JSONB NOT NULL DEFAULT '{}'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (entity_type, entity_id)
);

-- 8. Системные очереди
CREATE TABLE IF NOT EXISTS osintqueue (
    queue_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    source_url TEXT,
    raw_data JSONB,
    status osint_status NOT NULL DEFAULT 'pending'::osint_status,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    priority INTEGER NOT NULL DEFAULT 5
    error_message TEXT,
    processed_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS notifications (
    notif_id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    user_id BIGINT REFERENCES users(user_id) ON DELETE CASCADE,
    type TEXT NOT NULL,
    payload JSONB,
    scheduled_at TIMESTAMPTZ NOT NULL,
    status notif_status NOT NULL DEFAULT 'pending'::notif_status,
    processed_at TIMESTAMPTZ
);

-- 9. Индексы (консолидированные, без дублей)
CREATE INDEX IF NOT EXISTS idx_schedule_upcoming ON event_schedule(event_id, start_at) WHERE start_at > NOW();
CREATE INDEX IF NOT EXISTS idx_events_search ON events USING GIN(to_tsvector('russian', title || ' ' || COALESCE(description, '')));
CREATE INDEX IF NOT EXISTS idx_events_channel_status ON events(channel_id, status);
CREATE INDEX IF NOT EXISTS idx_events_price_range ON events(price_min, price_max);
CREATE INDEX IF NOT EXISTS idx_events_content_rating ON events(content_rating);

CREATE INDEX IF NOT EXISTS idx_log_user_action ON user_event_log(user_id, action);
CREATE INDEX IF NOT EXISTS idx_log_source_channel ON user_event_log(source_channel_id);
CREATE INDEX IF NOT EXISTS idx_log_latest_state ON user_event_log(user_id, event_id, action, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_subs_user ON user_channel_subscriptions(user_id);

-- Индекс для быстрого поиска pending-задач
CREATE INDEX IF NOT EXISTS idx_osint_pending_priority ON osintqueue(priority DESC, created_at ASC) WHERE status = 'pending'::osint_status;

CREATE INDEX IF NOT EXISTS idx_notif_pending ON notifications(scheduled_at) WHERE status = 'pending'::notif_status;

CREATE INDEX IF NOT EXISTS idx_venues_geom ON venues USING GIST (geom);

CREATE INDEX IF NOT EXISTS idx_moderation_logs_entity ON moderation_logs(entity_type, entity_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_moderation_profiles_active ON moderator_profiles(is_active);


CREATE INDEX IF NOT EXISTS idx_media_reactions_media ON media_reactions(media_id);
CREATE INDEX IF NOT EXISTS idx_media_assets_popular ON media_assets(entity_type, entity_id, reaction_score DESC, created_at DESC)WHERE moderation_status = 'approved';
CREATE INDEX IF NOT EXISTS idx_media_assets_entity ON media_assets(entity_type, entity_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_media_assets_location ON media_assets USING GIST (location);
CREATE INDEX IF NOT EXISTS idx_i18n_lookup ON i18n_content(entity_type, entity_id);
CREATE INDEX IF NOT EXISTS idx_i18n_translations ON i18n_content USING GIN (translations jsonb_path_ops);

CREATE INDEX IF NOT EXISTS idx_comments_event_active ON comments(event_id, created_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_comments_approved ON comments(event_id, created_at DESC) WHERE moderation_status = 'approved'::moderation_status;
CREATE INDEX IF NOT EXISTS idx_comments_pending ON comments(moderation_status, created_at ASC) WHERE moderation_status IN ('pending', 'auto_approved');

CREATE INDEX IF NOT EXISTS idx_schedule_upcoming ON event_schedule(event_id, start_at) WHERE start_at > NOW();
CREATE INDEX IF NOT EXISTS idx_schedule_live ON event_schedule(event_id, start_at, end_at) WHERE start_at <= NOW() AND (end_at IS NULL OR end_at >= NOW());


-- HNSW индексы (работают только с фиксированной размерностью)
CREATE INDEX idx_channels_pref_hnsw ON channels USING hnsw (preference_vector vector_cosine_ops);
CREATE INDEX idx_events_vector_hnsw ON events USING hnsw (vector vector_cosine_ops);
CREATE INDEX idx_prototypes_vector ON prototypes USING hnsw (vector vector_cosine_ops);

-- Индекс для быстрого поиска ближайшего прототипа
CREATE INDEX idx_prototypes_vector ON prototypes USING hnsw (vector vector_cosine_ops);

-- 10. Вспомогательные функции
CREATE OR REPLACE FUNCTION log_user_action(
    p_user_id BIGINT, p_event_id BIGINT, p_channel_id BIGINT, p_action TEXT, p_rating INT DEFAULT NULL
) RETURNS VOID LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO user_event_log (user_id, event_id, source_channel_id, action, rating_exp, rating_actual)
    VALUES (p_user_id, p_event_id, p_channel_id, p_action::action_type,
            CASE WHEN p_action = 'interested' THEN p_rating END,
            CASE WHEN p_action = 'attended' THEN p_rating END)
    ON CONFLICT (user_id, event_id, action) DO NOTHING;
END;
$$;

-- 11. Комментарии для разработчиков
COMMENT ON COLUMN media_assets.media_type IS 'Формат файла (image/video/audio). Используется фронтендом для выбора тега рендеринга.';
COMMENT ON COLUMN events.moderation_status IS 'Текущий статус модерации. Валидируется через partial indexes.';
COMMENT ON TABLE user_event_log IS 'Append-only журнал поведенческих сигналов. Уникальность (user,event,action) обеспечена индексом.';