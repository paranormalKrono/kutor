-- Устанавливаем переменные сессии для DO-блока
SET myapp.username = :'username';
SET myapp.dbname = :'dbname';

-- 1. Завершаем активные соединения пользователя
DO $$
DECLARE
    v_username TEXT := current_setting('myapp.username');
BEGIN
    PERFORM pg_terminate_backend(pid)
    FROM pg_stat_activity
    WHERE usename = v_username
      AND pid <> pg_backend_pid();
    
    RAISE NOTICE 'Активные соединения пользователя % завершены', v_username;
END
$$;

-- 2. Переключаемся на целевую базу данных для работы с её объектами
\c :dbname

-- 3. Передаем все объекты пользователя текущему пользователю (админу)
-- Требует прав SUPERUSER или членства в обеих ролях
REASSIGN OWNED BY :username TO CURRENT_USER;

-- 4. Удаляем все права и default privileges пользователя в этой БД
DROP OWNED BY :username;

-- 5. Удаляем роль (работает на уровне кластера)
DROP ROLE IF EXISTS :username;

RAISE NOTICE 'Пользователь % успешно удалён', :username;