import httpx
import json
from tenacity import retry, stop_after_attempt, wait_exponential, retry_if_exception_type
from fastapi import HTTPException, status

from src.config import get_settings
from src.services import redis

settings = get_settings()

class RecService:
    def __init__(self):
        self.client = httpx.AsyncClient(
            base_url=settings.RUST_ENGINE_URL,
            timeout=settings.REC_TIMEOUT,
            limits=httpx.Limits(max_keepalive_connections=10)
        )

    async def aclose(self):
        await self.client.aclose()

    @retry(
        stop=stop_after_attempt(3),
        wait=wait_exponential(multiplier=1, min=1, max=5),
        retry=retry_if_exception_type((httpx.ConnectError, httpx.TimeoutException))
    )
    async def get_recs(
        self,
        user_id: int,
        lat: float,
        lon: float,
        limit: int = 10
    ) -> dict:
        """Получает рекомендации из Rust-движка с кэшированием."""
        cache_key = f"recs:{user_id}:{int(lat*100)}:{int(lon*100)}:{limit}"
        
        if cached := await redis.get(cache_key):
            return json.loads(cached)

        try:
            resp = await self.client.post(
                "/score",
                json={"user_id": user_id, "lat": lat, "lon": lon, "limit": limit}
            )
            resp.raise_for_status()
            data = resp.json()
            
            await redis.setex(cache_key, settings.REC_CACHE_TTL, json.dumps(data))
            return data
            
        except httpx.HTTPStatusError as e:
            raise HTTPException(
                status_code=status.HTTP_502_BAD_GATEWAY,
                detail=f"Rec service error: {e.response.status_code}"
            )
        except Exception as e:
            # В проде: логировать через structlog
            raise HTTPException(
                status_code=status.HTTP_503_SERVICE_UNAVAILABLE,
                detail="Recommendation service unavailable"
            )