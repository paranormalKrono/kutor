# justfile — минимальная версия
set dotenv-load := true
set export := true
set windows-shell := ["C:\\Program Files\\Git\\bin\\sh.exe","-c"]

# ===== БАЗОВЫЕ =====

init-env:
    @test -f .env || cp .env.example .env
    @echo "✅ .env создан"

python-install:
    @echo "🐍 Python venv + deps..."
    python -m venv .venv
    .venv/bin/pip install --upgrade pip
    .venv/bin/pip install -e ./python_api/
    .venv/bin/pip install -e "./python_api/[dev]"
    @echo "✅ Python готов"

rust-install:
    @echo "🦀 Rust build + sqlx offline..."
    cd rust-engine && cargo build
    cd rust-engine && cargo sqlx prepare --workspace -- --all-targets
    @echo "✅ Rust готов"

angular-install:
    @echo "🅰️ pnpm install..."
    cd angular_app && corepack enable && pnpm install --frozen-lockfile
    @echo "✅ Angular готов"

angular-run:
    cd angular_app && ng serve

# ===== ПРОВЕРКИ =====

check-env:
    @test -f .env || (echo "❌ .env отсутствует. Запусти: just init-env" && exit 1)
    @echo "✅ .env существует"

check-python:
    @.venv/bin/python -c "import fastapi, sqlalchemy, pydantic" 2>/dev/null || (echo "❌ Python deps не установлены" && exit 1)
    @echo "✅ Python зависимости готовы"

check-rust:
    @cd rust-engine && cargo check --quiet || (echo "❌ Rust не собирается" && exit 1)
    @echo "✅ Rust компилируется"

check-angular:
    @test -d angular_app/node_modules || (echo "❌ Angular deps не установлены" && exit 1)
    @echo "✅ Angular зависимости готовы"

# ===== ВСПОМОГАТЕЛЬНЫЕ =====

clean:
    rm -rf .venv python_api/__pycache__
    cd rust-engine && cargo clean
    cd angular_app && rm -rf node_modules .angular
    @echo "🧹 Очистка завершена"


# ===== ПРОВЕРКИ (LOCAL-ONLY) =====
check-db-local:
    @echo "🔍 Проверяем доступность PostgreSQL..."
    @pg_isready -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} >/dev/null 2>&1 || (echo "❌ PostgreSQL не запущен. Запустите его вручную." && exit 1)
    @echo "✅ PostgreSQL доступен"

# 🔗 Основная проверка проекта
verify: check-env check-python check-rust check-angular check-db-local sqlx-prepare-check
    @echo "🟢 Все проверки пройдены"

# 🔗 Полная настройка с нуля
setup: init-env python-install rust-install angular-install db-local-start
    @echo "🚀 Проект настроен и готов к разработке!"


# ===== БАЗА ДАННЫХ =====

# 🟢 ЕДИНАЯ ТОЧКА ВХОДА: запуск, миграция, генерация кэша
db-start: check-env
    @echo "🐳 Запускаем инфраструктуру..."
    docker compose up -d db redis
    @echo "⏳ Ожидание готовности PostgreSQL..."
    @until docker exec kutor-db pg_isready -U ${DB_USER} -d ${DB_NAME} >/dev/null 2>&1; do \
        sleep 1; \
    done
    @echo "🔄 Применяем миграции..."
    cd rust-engine && cargo sqlx migrate run
    @echo "🔨 Генерируем кэш sqlx..."
    cd rust-engine && cargo sqlx prepare --workspace
    @echo "✅ БД готова. Подключайтесь через DBeaver или запускайте приложение."

# 🟡 Проверка состояния (без вывода ошибок, только статус)
db-status:
    @docker compose ps db redis 2>/dev/null | grep -q "Up" && echo "🟢 Контейнеры запущены" || echo "🔴 Контейнеры остановлены"
    @cd rust-engine && cargo sqlx migrate info >/dev/null 2>&1 && echo "🟢 Миграции применены" || echo "🟡 Миграции не применены"

# 🟠 Остановка (сохраняет данные в томах)
db-stop:
    @echo "🛑 Останавливаем контейнеры..."
    docker compose stop db redis

# 🔴 Полный сброс (удаляет тома и все данные!)
db-reset:
    @echo "⚠️ ВНИМАНИЕ: Все данные БД будут уничтожены!"
    @read -p "Введите 'yes' для подтверждения: " confirm && [ "$$confirm" = "yes" ] || (echo "Отменено" && exit 1)
    docker compose down -v
    just db-start

# 🔌 Интерактивная консоль psql внутри контейнера
db-shell:
    docker exec -it kutor-db psql -U ${DB_USER} -d ${DB_NAME}

# 📜 Логи PostgreSQL
db-logs:
    docker compose logs -f db

# ===== SQLX КЭШ =====

# 🔄 Ручное обновление кэша (используется при изменении query! / query_as!)
sqlx-prepare:
    @echo "🔨 Обновляем кэш sqlx (sqlx-data.json)..."
    cd rust-engine && cargo sqlx prepare --workspace
    @echo "✅ Кэш обновлён"

# ✅ Проверка кэша (без перезаписи, для CI/pre-commit)
sqlx-prepare-check:
    @echo "🔍 Проверяем целостность кэша..."
    cd rust-engine && cargo sqlx prepare --check --workspace
    @echo "✅ Кэш актуален"

# 🆕 Новая миграция
migrate-new +name:
    @echo "📝 Создаём миграцию: {{name}}"
    cd rust-engine && cargo sqlx migrate add "{{name}}"
    @echo "✅ Файл создан в rust-engine/migrations/"

# ===== ЛОКАЛЬНАЯ БД =====
db-local-start: check-env
    @echo "🔍 1/4 Проверка соединения с PostgreSQL..."
    @pg_isready -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} >/dev/null 2>&1 || { \
        echo "❌ PostgreSQL не отвечает на ${DB_HOST}:${DB_PORT}"; \
        echo "💡 Решение: запустите службу БД"; \
        echo "   Linux: sudo systemctl start postgresql"; \
        echo "   macOS: brew services start postgresql"; \
        echo "   Win:   pg_ctl start -D 'C:\\Program Files\\PostgreSQL\\16\\data'"; \
        exit 1; \
    }

    @echo "📦 2/4 Создание БД ${DB_NAME}..."
    @env PGPASSWORD=${DB_PASSWORD} createdb -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} ${DB_NAME} 2>/dev/null || { \
        echo "ℹ️  БД уже существует или нет прав. Продолжаем..."; \
    }

    @echo "🔄 3/4 Применение миграций..."
    @cd rust-engine && cargo sqlx migrate run || { \
        echo "❌ Ошибка миграций! Возможные причины:"; \
        echo "  1. Синтаксическая ошибка в файле rust-engine/migrations/*.sql"; \
        echo "  2. Неверный DATABASE_URL в .env (проверьте логин/пароль/порт/SSL)"; \
        echo "  3. Попытка применить уже существующую миграцию"; \
        echo "💡 Быстрое решение:"; \
        echo "   • Исправьте .sql → just db-local-migrate"; \
        echo "   • Полный сброс: just db-local-reset"; \
        exit 1; \
    }

    @echo "🔨 4/4 Генерация кэша sqlx..."
    @cd rust-engine && cargo sqlx prepare --workspace || { \
        echo "❌ Ошибка генерации кэша!"; \
        echo "💡 Проверьте:"; \
        echo "   1. Успешно ли прошёл шаг 3 (миграции)"; \
        echo "   2. Наличие файла sqlx-data.json в rust-engine/"; \
        echo "💡 Восстановление:"; \
        echo "   rm -f rust-engine/sqlx-data.json"; \
        echo "   cargo sqlx prepare --workspace"; \
        exit 1; \
    }

    @echo "✅ Локальная БД готова. DBeaver → Read-only → ${DB_HOST}:${DB_PORT}/${DB_NAME}"
# 🟡 Только применение новых миграций (без пересоздания БД)
db-local-migrate:
    @echo "🔄 Применяем миграции к локальной БД..."
    cd rust-engine && cargo sqlx migrate run
    @echo "✅ Миграции применены"

# 🟠 Сброс локальной БД (удаляет только dev-базу, системные не трогает)
# 🟢 Полный сброс: удаляет БД, создаёт заново, мигрирует, кэширует
db-local-reset: check-env
    @echo "⚠️ ВНИМАНИЕ: Удаление базы ${DB_NAME}..."
    
    # 1. Пытаемся удалить базу. Игнорируем ошибку, если базы нет.
    @-env PGPASSWORD=${DB_PASSWORD} dropdb -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} --if-exists ${DB_NAME}
    @echo "✅ Базa ${DB_NAME} полностью удалена."

# 🔌 Интерактивная консоль psql
db-local-shell:
    psql -U ${DB_USER} -h ${DB_HOST} -p ${DB_PORT} -d ${DB_NAME}

# 📊 Быстрая проверка состояния
db-local-status:
    @pg_isready -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} >/dev/null 2>&1 && echo "🟢 PostgreSQL запущен" || echo "🔴 PostgreSQL недоступен"
    @cd rust-engine && cargo sqlx migrate info >/dev/null 2>&1 && echo "🟢 Миграции применены" || echo "🟡 Миграции не применены"


# ===== УПРАВЛЕНИЕ ПОЛЬЗОВАТЕЛЯМИ БД =====

# 🟢 Настройка пользователя
setup-dev-user:
	@echo "🚀 Создание пользователя '{DB_DEV_NAME}'..."
	@echo "${DB_DEV_NAME} in -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} -d ${DB_NAME}"
	@PGPASSWORD=${DB_PASSWORD} PGCLIENTENCODING=UTF8 psql -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} -d ${DB_NAME} \
		-v ON_ERROR_STOP=1 \
		-v username=${DB_DEV_NAME} \
		-v pass=${DB_DEV_PASSWORD} \
		-f queries/create_user.sql || { echo "❌ Ошибка создания"; exit 1; }
	
	@echo "Выдача прав..."
	@PGPASSWORD=${DB_PASSWORD} PGCLIENTENCODING=UTF8 psql -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} -d ${DB_NAME} \
		-v ON_ERROR_STOP=1 \
		-v username=${DB_DEV_NAME} \
		-v dbname=${DB_NAME} \
		-f queries/grant_user.sql || { \
			echo "⚠️ Ошибка грантов. Откат..."; \
			just revert-dev-user "{DB_DEV_NAME}" ${DB_NAME}; \
			exit 1; \
		}
	@echo "✅ Готово!"
revert-dev-user:
	@echo "♻️ Удаление пользователя '${DB_DEV_NAME}'..."
	@PGPASSWORD=${DB_PASSWORD} PGCLIENTENCODING=UTF8 psql -h ${DB_HOST} -p ${DB_PORT} -U ${DB_USER} -d ${DB_NAME} \
		-v ON_ERROR_STOP=1 \
		-v username=${DB_DEV_NAME} \
		-v dbname=${DB_NAME} \
		-f queries/drop_user.sql || { echo "❌ Ошибка отката"; exit 1; }
	@echo "✅ Откат выполнен."

ctl_stop:
    pg_ctl -D  "C:/Program Files/PostgreSQL/18/data" stop

ctl_start:
    pg_ctl -D  "C:/Program Files/PostgreSQL/18/data" start

ps := "powershell -NoProfile -NonInteractive -Command"
ctl_service_start: 
    # powershell
    net stop postgresql-x64-18

ctl_autostart_stop:
    # powershell
    {{ps}} "Set-Service -Name 'postgresql-x64-18' -StartupType Disabled"
