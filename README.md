# KU-TOR — Event Discovery Platform

A multi-service event discovery platform with vector-based recommendations, geospatial search, and multi-channel content delivery.

## Description

### EN
KU-TOR is a production-ready event platform that combines high-performance Rust backend with Python services, Angular frontend, and Telegram bot integration. The system features:

- **Vector-based recommendations** using pgvector for semantic event matching
- **Geospatial search** with PostGIS for location-aware event discovery
- **Multi-channel delivery** — Angular SPA + Telegram bot sharing the same business logic
- **Clean Architecture** with strict separation of Domain, Application, and Infrastructure layers
- **Automated infrastructure** via Docker Compose (PostgreSQL, Redis, MinIO)
- **Development workflow automation** with Justfile for one-command setup
- **Content moderation pipeline** with OSINT queue for external data ingestion
- **Media asset management** with S3-compatible storage (MinIO)

The platform handles events, venues, channels, user subscriptions, reviews, comments, and a full moderation workflow with role-based access control.

### RU
KU-TOR — готовая к продакшену платформа для поиска и открытия событий, объединяющая высокопроизводительный бэкенд на Rust с сервисами на Python, Angular-фронтендом и Telegram-ботом. Система включает:

- **Векторные рекомендации** на основе pgvector для семантического поиска событий
- **Геопространственный поиск** с PostGIS для поиска событий по местоположению
- **Многоканальная доставка** — Angular SPA + Telegram-бот, использующие общую бизнес-логику
- **Чистая архитектура** со строгим разделением на слои Domain, Application и Infrastructure
- **Автоматизированная инфраструктура** через Docker Compose (PostgreSQL, Redis, MinIO)
- **Автоматизация процесса разработки** через Justfile для настройки в одну команду
- **Конвейер модерации контента** с OSINT-очередью для загрузки внешних данных
- **Управление медиа-ассетами** с S3-совместимым хранилищем (MinIO)

Платформа обрабатывает события, площадки, каналы, подписки пользователей, отзывы, комментарии и полный цикл модерации с ролевым доступом.


## Features

- **Smart recommendations** via pgvector embeddings (32-dim)
- **Geospatial event search** with PostGIS geometry types
- **Role-based access** (user / moderator / admin)
- **Full localization** (IETF language tags, IANA timezones, ISO 4217 currencies)
- **Behavioral analytics** — append-only user action logs
- **Telegram bot integration** sharing business logic with API
- **Content moderation** with manual + auto-approval workflows
- **Media management** via S3-compatible MinIO
- **OSINT ingestion queue** for external event sources
- **High-performance** Rust core with async I/O

## Tools

- **Rust** — core engine (axum, tokio, sqlx)
- **Python** — auxiliary services (FastAPI, SQLAlchemy)
- **Angular** — SPA frontend
- **PostgreSQL 18** — primary datastore with pgvector + PostGIS
- **Redis 7** — caching and async queues
- **MinIO** — S3-compatible media storage
- **Docker Compose** — containerized infrastructure
- **Just** — task runner for development workflow

## Libraries

**Rust Core:**
- `axum` 0.8 — web framework
- `tokio` 1.52 — async runtime
- `sqlx` 0.8 — compile-time verified SQL with offline mode
- `pgvector` — vector search embeddings
- `bb8` + `bb8-redis` — async connection pools
- `teloxide` 0.17 — Telegram bot framework
- `jsonwebtoken` — JWT authentication
- `chrono` + `chrono-tz` — datetime handling
- `tracing` — structured logging
- `serde` + `serde_json` — serialization
- `reqwest` + `scraper` — external data ingestion
- `prometheus` — metrics

**Python:**
- FastAPI, SQLAlchemy, Pydantic

**Angular:**
- Angular + pnpm

## Getting Started

### Prerequisites

- Rust (latest stable)
- Python 3.11+
- Node.js 20+ with pnpm
- Docker & Docker Compose
- PostgreSQL 18 (for local mode)
- Just (task runner)

### One-Command Setup

```bash
just setup
```

This will:

    Create .env from example
    Install Python dependencies in venv
    Build Rust engine
    Install Angular dependencies
    Start PostgreSQL locally
    Apply migrations
    Generate sqlx offline cache

### Start Infrastructure

```bash
just db-start       # Docker Compose (Postgres + Redis + MinIO)
just verify         # Run all health checks
```

### Run Services
```bash
# Rust backend
cd rust-engine && cargo run

# Python API
.venv/bin/python -m python_api

# Angular dev server
just angular-run

# Telegram bot (in Docker)
docker compose up telegram_bot
```

# Database Commands
```bash
just db-start           # Start containers + migrate + cache
just db-status          # Check infrastructure state
just db-reset           # Full reset (WARNING: deletes all data)
just db-shell           # Interactive psql console
just migrate-new <name> # Create new migration
just sqlx-prepare       # Regenerate sqlx offline cache
```

# Project Structure
```bash
.
├── rust-engine/          # Rust core (axum + sqlx)
│   ├── src/              # Application source
│   ├── queries/          # SQL files (create_user, grant_user, etc.)
│   └── migrations/       # Database migrations
├── python_api/           # Python services (FastAPI)
├── angular_app/          # Angular SPA
├── docker/               # Dockerfiles
│   └── compose.yml       # Infrastructure
├── justfile              # Task automation
└── .env.example          # Configuration template
```

# Environment Variables
Key configuration groups (see .env.example):

    Database: PostgreSQL connection, pool sizes, SSL
    Redis: Cache and queue configuration
    MinIO: S3-compatible storage credentials
    Auth: JWT secrets and expiration
    Services: Port assignments
    Telegram: Bot token for teloxide


