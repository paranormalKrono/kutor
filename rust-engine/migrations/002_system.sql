-- Системный пользователь для авто-импорта
INSERT INTO users (user_id, username, created_at, status)
VALUES 
    (-999, 'osint_bot', NOW(), 'system'),
    (-998, 'system', NOW(), 'system')
ON CONFLICT (user_id) DO NOTHING;

-- Системные каналы (НЕЛЬЗЯ создавать с такими ID вручную)
INSERT INTO channels (channel_id, owner_id, title, description, status, is_verified, created_at)
VALUES 
    -- OSINT Auto-Import: события из внешних источников
    (-999, -999, 'OSINT Auto-Import', 'Events imported automatically from external sources via OSINT pipeline', 'system', TRUE, NOW()),
    -- Reserved: будущие системные функции
    (-998, -998, 'Reserved', 'Reserved for future system use', 'system', FALSE, NOW())
ON CONFLICT (channel_id) DO NOTHING;

-- === Блокировка создания событий в системных каналах через триггер ===
CREATE OR REPLACE FUNCTION prevent_system_channel_insert()
RETURNS TRIGGER AS $$
BEGIN
    IF NEW.channel_id < 0 THEN
        RAISE EXCEPTION 'Cannot create events in system channels (channel_id < 0)';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_prevent_system_channel_event
    BEFORE INSERT ON events
    FOR EACH ROW
    EXECUTE FUNCTION prevent_system_channel_insert();

-- === Исключение: разрешаем OSINT-боту добавлять в канал -999 ===
-- Для этого проверяем не канал, а источник: source_url IS NOT NULL → OSINT
-- Или добавим отдельный флаг is_osint_import в events
ALTER TABLE events ADD COLUMN IF NOT EXISTS is_osint_import BOOLEAN NOT NULL DEFAULT FALSE;

-- Обновляем триггер: разрешаем, если is_osint_import = true
CREATE OR REPLACE FUNCTION prevent_system_channel_insert()
RETURNS TRIGGER AS $$
BEGIN
    IF NEW.channel_id < 0 AND NOT NEW.is_osint_import THEN
        RAISE EXCEPTION 'Cannot create events in system channels (channel_id < 0) unless is_osint_import = true';
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;