# src/main.py
from contextlib import asynccontextmanager
from typing import Any, AsyncGenerator

from fastapi import Depends, FastAPI
from fastapi.middleware.cors import CORSMiddleware
from sqlalchemy.ext.asyncio import AsyncSession

from src.api import content, events
from src.config import get_settings
from src.database import engine, get_db
from src.services.rec_service import RecService
from src.api import events, auth, channels, media

settings = get_settings()

@asynccontextmanager
async def lifespan(app: FastAPI) -> AsyncGenerator[None, None]:
    """Lifecycle: инициализация и очистка ресурсов."""
    # Startup: создать таблицы (только в dev!)
    if settings.APP_ENV == "development":
        async with engine.begin() as conn:
            from src.models.base import Base
            await conn.run_sync(Base.metadata.create_all)
    
    yield
    
    # Shutdown: закрыть соединения
    await engine.dispose()


app = FastAPI(
    title="Ku-Tor API",
    version="0.1.0",
    lifespan=lifespan,
    docs_url="/docs" if settings.APP_ENV == "development" else None,
    redoc_url="/redoc" if settings.APP_ENV == "development" else None,
)

# CORS для Angular
app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:4200", "http://angular_app:4200"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# Роуты
app.include_router(events.router, prefix="/api/v1")
app.include_router(content.router, prefix="/api/v1")
app.include_router(channels.router, prefix="/api/v1")
app.include_router(auth.router, prefix="/api/v1/auth")

# Dependency для RecService с авто-закрытием
async def get_rec_service() -> AsyncGenerator[RecService, None]:
    service = RecService()
    try:
        yield service
    finally:
        await service.aclose()


@app.get("/api/v1/recommendations/{user_id}")
async def get_recommendations(
    user_id: int,
    lat: float = 55.75,
    lon: float = 37.62,
    limit: int = 10,
    rec_service: RecService = Depends(get_rec_service),
) -> dict[str, Any]:
    return await rec_service.get_recs(user_id, lat, lon, limit)


@app.get("/health")
async def health() -> dict[str, str]:
    return {"status": "ok", "version": "0.1.0"}