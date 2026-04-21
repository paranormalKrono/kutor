set dotenv-load := true
set export := true

setup: init-env python-install rust-install angular-install db-migrate
    @echo "🚀 Проект полностью настроен!"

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
    cd rust_engine && cargo build
    cd rust_engine && cargo sqlx prepare --workspace -- --all-targets
    @echo "✅ Rust готов"

rust-migrate:
    @echo "🔄 sqlx migrate..."
    cd rust_engine && sqlx migrate run
    @echo "✅ Миграции Rust применены"

angular-install:
    @echo "🅰️ pnpm install..."
    cd angular_app && corepack enable && pnpm install --frozen-lockfile
    @echo "✅ Angular готов"

db-migrate:
    @echo "🔄 Применяем миграции (sqlx)..."
    cd rust_engine && sqlx migrate run
    @echo "✅ Схема БД актуальна"

migrate-new +name:
    cd rust_engine && sqlx migrate add "{{ name }}"

# === ПРОВЕРКИ ===
verify: check-env check-python check-rust check-angular check-db check-migrations
    @echo "🟢 Все проверки пройдены. Можно работать."

check-env:
    @test -f .env || (echo "❌ .env отсутствует. Запусти: just init-env" && exit 1)
    @echo "✅ .env существует"

check-python:
    @.venv/bin/python -c "import fastapi, sqlalchemy, pydantic" 2>/dev/null || (echo "❌ Python deps не установлены. Запусти: just python-install" && exit 1)
    @echo "✅ Python зависимости готовы"

check-rust:
    @cd rust_engine && cargo check --quiet || (echo "❌ Rust не собирается. Запусти: just rust-install" && exit 1)
    @echo "✅ Rust компилируется"

check-angular:
    @test -d angular_app/node_modules || (echo "❌ Angular deps не установлены. Запусти: just angular-install" && exit 1)
    @echo "✅ Angular зависимости готовы"

check-db:
    @.venv/bin/python -c "import asyncpg, asyncio; asyncio.run(asyncpg.connect('${DATABASE_URL}'))" 2>/dev/null || (echo "❌ Нет подключения к БД. Проверь DATABASE_URL и запуск PostgreSQL" && exit 1)
    @echo "✅ БД доступна"

check-migrations:
    @cd rust_engine && sqlx migrate info >/dev/null 2>&1 || (echo "❌ Миграции не применены или sqlx не настроен. Запусти: just db-migrate" && exit 1)
    @echo "✅ Миграции применены"

# === ВСПОМОГАТЕЛЬНЫЕ ===
clean:
    rm -rf .venv python_api/__pycache__
    cd rust_engine && cargo clean
    cd angular_app && rm -rf node_modules .angular
    @echo "🧹 Очистка завершена"
