from functools import lru_cache
from pydantic_settings import BaseSettings, SettingsConfigDict

class Settings(BaseSettings):
    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        extra="ignore"
    )
    
    # App
    APP_ENV: str = "development"
    LOG_LEVEL: str = "INFO"
    
    # Database
    DATABASE_URL: str = "postgresql+asyncpg://afisha:secret@db:5432/kutordb"
    
    # Redis
    REDIS_URL: str = "redis://redis:6379/0"
    
    # Rust Engine
    RUST_ENGINE_URL: str = "http://rust_engine:3001"
    REC_TIMEOUT: float = 8.0
    REC_CACHE_TTL: int = 300
    
    # S3 / MinIO настройки
    S3_ENDPOINT: str = "http://localhost:9000"  # Для MinIO локально
    S3_BUCKET: str = "kutor-media"
    S3_ACCESS_KEY: str = "minioadmin"
    S3_SECRET_KEY: str = "minioadmin"
    S3_PUBLIC_URL: str = "http://localhost:9000"  # Для отдачи ссылок на фронт
    
    # JWT
    JWT_SECRET: str = "change-me-in-prod"
    JWT_ALGORITHM: str = "HS256"
    ACCESS_TOKEN_EXPIRE_MINUTES: int = 30

@lru_cache(maxsize=1)
def get_settings() -> Settings:
    return Settings()