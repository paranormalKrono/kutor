# src/api/content.py
import hashlib, json
from typing import Optional, Any

from fastapi import APIRouter, Depends, Header, HTTPException, Request, Response, status
from sqlalchemy import text
from sqlalchemy.ext.asyncio import AsyncSession

from src.database import get_db
from src.services.redis import redis
from src.utils.i18n import resolve_lang

router = APIRouter(prefix="/content", tags=["i18n"])

@router.get("/events/{event_id}")
async def get_event_content(
    event_id: int, request: Request, response: Response,
    accept_language: Optional[str] = Header(None),
    db: AsyncSession = Depends(get_db)
) -> Optional[dict[str, Any]]:
    lang = resolve_lang(accept_language)
    cache_key = f"content:event:{event_id}:{lang}"
    etag_key = f"etag:content:event:{event_id}"
    
    if_none_match = request.headers.get("if-none-match")
    cached_etag = await redis.get(etag_key)
    if if_none_match and cached_etag == if_none_match:
        response.status_code = 304
        return None

    if cached := await redis.get(cache_key):
        payload = json.loads(cached)
        response.headers["ETag"] = str(cached_etag)
        response.headers["Cache-Control"] = "public, max-age=300, stale-while-revalidate=60"
        return payload

    query = text("""
        SELECT translations ->> :lang AS data, EXTRACT(EPOCH FROM updated_at)::bigint AS updated
        FROM i18n_content WHERE entity_type = 'event' AND entity_id = :eid
    """)
    row = (await db.execute(query, {"lang": lang, "eid": event_id})).first()
    
    if not row or not row.data:
        raise HTTPException(status_code=404, detail="Content not found")
    
    data = json.loads(row.data)
    payload = {"title": data["title"], "description": data["description"], "updated": row.updated}
    etag = hashlib.md5(json.dumps(payload, sort_keys=True).encode()).hexdigest()
    
    await redis.setex(cache_key, 300, json.dumps(payload))
    await redis.set(etag_key, etag)
    
    response.headers["ETag"] = etag
    response.headers["Cache-Control"] = "public, max-age=300, stale-while-revalidate=60"
    return payload