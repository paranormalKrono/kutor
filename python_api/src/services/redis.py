# src/services/redis.py
import redis.asyncio as aioredis
from src.config import get_settings

settings = get_settings()

# Явно создаём и экспортируем асинхронный клиент
# Методы .get(), .setex(), .delete() уже встроены в aioredis.Redis
redis: aioredis.Redis = aioredis.from_url(
    settings.REDIS_URL,
    decode_responses=True,
    retry_on_timeout=True,
    socket_keepalive=True,
    health_check_interval=30,
)