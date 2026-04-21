# src/services/rust_client.py
import httpx
import json
from typing import Optional, List, Dict, Any
from pydantic import BaseModel, Field
from tenacity import retry, stop_after_attempt, wait_exponential, retry_if_exception_type
from fastapi import HTTPException, status

from src.config import get_settings
from src.utils.pagination import PageResponse
from src.schemas.event import EventBriefOut

settings = get_settings()

class SearchIn(BaseModel):
    query: Optional[str] = None
    date_from: Optional[str] = None
    date_to: Optional[str] = None
    tag: Optional[str] = None
    lat: Optional[float] = None
    lon: Optional[float] = None
    radius_km: Optional[float] = None
    page: int = Field(1, ge=1)
    limit: int = Field(20, ge=1, le=100)

class RustClient:
    def __init__(self):
        self.client = httpx.AsyncClient(
            base_url=settings.RUST_ENGINE_URL,
            timeout=settings.REC_TIMEOUT,
            limits=httpx.Limits(max_keepalive_connections=20)
        )

    @retry(
        stop=stop_after_attempt(3),
        wait=wait_exponential(multiplier=0.5, min=0.5, max=3),
        retry=retry_if_exception_type((httpx.ConnectError, httpx.TimeoutException)),
        reraise=True
    )
    async def _request(self, method: str, path: str, json: dict) -> dict:
        try:
            resp = await self.client.request(method, path, json=json)
            if 400 <= resp.status_code < 500:
                raise HTTPException(
                    status_code=resp.status_code,
                    detail=resp.json().get("detail", "Rust validation error")
                )
            resp.raise_for_status()
            return resp.json()
        except httpx.HTTPStatusError as e:
            raise HTTPException(
                status_code=status.HTTP_502_BAD_GATEWAY,
                detail=f"Rust service error: {e.response.status_code}"
            )

    async def search(self, params: SearchIn) -> PageResponse[EventBriefOut]:
        raw = await self._request("POST", "/v1/search", params.model_dump(exclude_none=True))
        items = [EventBriefOut(**item) for item in raw.get("items", [])]
        return PageResponse.create(items, raw.get("total", 0), params.page, params.limit)

    async def get_recommendations(self, user_id: int, lat: float, lon: float, limit: int = 10) -> dict:
        return await self._request("POST", "/v1/recommendations", {
            "user_id": user_id, "lat": lat, "lon": lon, "limit": limit
        })