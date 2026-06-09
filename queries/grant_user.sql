-- queries/grant_user.sql
-- Ожидаемая переменная psql: :username

-- Передаем переменную в настройки сеанса
SET myapp.username TO :'username';

DO $$
DECLARE
    v_username TEXT := current_setting('myapp.username');
BEGIN
    -- 1. Право на использование схемы public
    EXECUTE format('GRANT USAGE ON SCHEMA public TO %I', v_username);
    
    -- 2. Права на существующие таблицы (SELECT, INSERT, UPDATE, DELETE)
    EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO %I', v_username);
    
    -- 3. Права на будущие таблицы (Default Privileges)
    -- Важно: это устанавливает права только для объектов, созданных тем пользователем, 
    -- который выполняет этот скрипт (обычно superuser или владелец БД).
    EXECUTE format('ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO %I', v_username);
    
    -- 4. Права на последовательности (для SERIAL/BIGSERIAL колонок)
    EXECUTE format('GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO %I', v_username);
    EXECUTE format('ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT USAGE, SELECT ON SEQUENCES TO %I', v_username);
    
    RAISE NOTICE 'Права для пользователя % в базе % выданы', v_username, current_database();
END
$$;

RESET myapp.username;