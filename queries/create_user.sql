-- queries/create_user.sql
-- Ожидаемые переменные psql: :username, :pass

-- Передаем переменные psql в настройки сеанса, чтобы использовать их внутри DO блока
SET myapp.username = :'username';
SET myapp.password = :'pass';

DO $$
DECLARE
    v_username TEXT := current_setting('myapp.username');
    v_password TEXT := current_setting('myapp.password');
BEGIN
    -- Проверяем существование роли
    IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = v_username) THEN
        EXECUTE format('CREATE ROLE %I WITH LOGIN PASSWORD %L', v_username, v_password);
        RAISE NOTICE 'Роль % успешно создана', v_username;
    ELSE
        -- Если роль есть, обновляем пароль (на случай, если он изменился)
        EXECUTE format('ALTER ROLE %I WITH LOGIN PASSWORD %L', v_username, v_password);
        RAISE NOTICE 'Роль % уже существует, пароль обновлен', v_username;
    END IF;
END
$$;

-- Очищаем настройки сеанса
RESET myapp.username;
RESET myapp.password;