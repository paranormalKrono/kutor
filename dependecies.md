# 🛠️ Зависимости проекта

## 🔹 Для локальной разработки

| Программа | Мин. версия | Установка | Проверка |
|-----------|-------------|-----------|----------|
| **Rust** | 1.75+ | [rustup](https://rustup.rs) | `rustc --version` |
| **Cargo** | 1.75+ | через rustup | `cargo --version` |
| **PostgreSQL** | 15.x | [инструкция](#postgresql) | `psql --version` |
| **Redis** | 7.x | `brew install redis` / `apt install redis` | `redis-server --version` |
| **Python** | 3.11+ | `pyenv install 3.11` / [python.org](https://python.org) | `python --version` |
| **pnpm** | 8.x+ | `corepack enable` / `npm i -g pnpm` | `pnpm --version` |
| **Node.js** | 18.x+ | `nvm install 18` / [nodejs.org](https://nodejs.org) | `node --version` |
| **just** | 1.x | `cargo install just` / [just.systems](https://just.systems) | `just --version` |
| **sqlx-cli** | 0.7+ | `cargo install sqlx-cli --features postgres` | `sqlx --version` |

## 🔹 Опционально (для продвинутой отладки)

| Программа | Зачем | Установка |
|-----------|-------|-----------|
| **pgcli** | Улучшенный psql с автодополнением | `pip install pgcli` |
| **redis-cli** | Интерактивный клиент Redis | `brew install redis` / `apt install redis-tools` |
| **httpie** | Удобный CLI для тестирования API | `brew install httpie` / `pip install httpie` |
| **watchexec** | Авто-пересборка при изменении файлов | `cargo install watchexec-cli` |

## 🔹 Docker (всё включено)

Для запуска через `docker-compose` **ничего дополнительно ставить не нужно**, кроме:
- [Docker](https://docs.docker.com/get-docker/) 24.x+
- [Docker Compose](https://docs.docker.com/compose/install/) v2.x+

Проверка:
```bash
docker --version && docker-compose --version