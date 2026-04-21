# src/repos/event_repo.py
from datetime import datetime, timezone
from typing import Any, Optional, List

from sqlalchemy import select, insert, update
from sqlalchemy.dialects.postgresql import insert as pg_insert
from sqlalchemy.ext.asyncio import AsyncSession

from src.models.event import Event, EventSchedule, UserEventLog
from src.models.comment import Comment
from src.models.channel import Channel
from src.schemas.event import (
    EventCreateIn, EventOut, EventBriefOut, CoverUpdateIn
)
from src.utils.pagination import PageResponse, paginate_query
from src.services.rust_client import RustClient, SearchIn

class EventRepo:
    rust = RustClient()  # Клиент для вызовов в Rust

    # === PYTHON CRUD (простые операции) ===
    @staticmethod
    async def create(db: AsyncSession, owner_id: int, data: EventCreateIn) -> dict[str, int]:
        ev_stmt = pg_insert(Event).values(
            channel_id=data.channel_id, venue_id=data.venue_id,
            title=data.title, description=data.description,
            is_series=data.is_series, status_id=2
        ).returning(Event.id)
        result = await db.execute(ev_stmt)
        event_id = result.scalar_one()

        now = datetime.now(timezone.utc)
        await db.execute(insert(EventSchedule).values(
            event_id=event_id, start_at=data.start_at,
            end_at=data.end_at, is_past=data.start_at < now
        ))
        return {"event_id": event_id, "status_id": 2}

    @staticmethod
    async def get_active_paginated(
        db: AsyncSession, page: int, limit: int, date_from: Optional[datetime] = None
    ) -> PageResponse[EventOut]:
        stmt = (
            select(
                Event.id.label("event_id"), Event.title,
                EventSchedule.start_at, Channel.title.label("channel_name")
            )
            .join(EventSchedule, Event.id == EventSchedule.event_id)
            .join(Channel, Event.channel_id == Channel.id)
            .where(Event.status_id.in_([2, 3]), EventSchedule.is_past == False)
            .order_by(EventSchedule.start_at)
        )
        if date_from:
            stmt = stmt.where(EventSchedule.start_at >= date_from)
        
        rows, total = await paginate_query(db, stmt, page, limit)
        items = [EventOut(**dict(r._mapping)) for r in rows]
        return PageResponse.create(items, total, page, limit)

    @staticmethod
    async def add_comment(
        db: AsyncSession, event_id: int, author_id: int,
        content: str, parent_id: Optional[int] = None
    ) -> dict[str, Any]:
        depth = 0
        if parent_id:
            parent_q = select(Comment.depth, Comment.event_id).where(Comment.id == parent_id)
            parent_row = (await db.execute(parent_q)).first()
            if not parent_row or parent_row.event_id != event_id:
                from fastapi import HTTPException, status
                raise HTTPException(
                    status_code=status.HTTP_404_NOT_FOUND if not parent_row else status.HTTP_400_BAD_REQUEST,
                    detail="Invalid parent comment"
                )
            depth = parent_row.depth + 1

        stmt = insert(Comment).values(
            author_id=author_id, event_id=event_id, parent_id=parent_id,
            content=content, depth=depth
        ).returning(Comment.id, Comment.created_at)
        result = await db.execute(stmt)
        row = result.first()
        if not row:
            raise RuntimeError("Failed to insert comment")
        return {
            "comment_id": row.id, "author_id": author_id,
            "content": content, "depth": depth, "created_at": row.created_at
        }

    @staticmethod
    async def log_interaction(
        db: AsyncSession, user_id: int, event_id: int,
        action: str, rating: Optional[int] = None
    ) -> dict[str, str]:
        exp = rating if action == "interested" else None
        actual = rating if action == "attended" else None
        stmt = pg_insert(UserEventLog).values(
            user_id=user_id, event_id=event_id, action=action,
            rating_exp=exp, rating_actual=actual,
            created_at=datetime.now(timezone.utc)
        ).on_conflict_do_nothing(
            index_elements=["user_id", "event_id", "action"]  # type: ignore[arg-type]
        )
        await db.execute(stmt)
        return {"status": "logged"}

    @staticmethod
    async def set_cover(
        db: AsyncSession, event_id: int, cover_url: str, owner_id: int
    ) -> Optional[dict]:
        # Проверка прав
        check = select(Event.id).join(Channel).where(
            Event.id == event_id, Channel.owner_id == owner_id
        )
        if not (await db.execute(check)).scalar_one_or_none():
            from fastapi import HTTPException
            raise HTTPException(status_code=403, detail="Channel access denied")
        
        stmt = update(Event).where(Event.id == event_id).values(cover_url=cover_url).returning(Event)
        result = await db.execute(stmt)
        event = result.scalar_one_or_none()
        if not event:
            return None
        return {"event_id": event.id, "title": event.title, "cover_url": event.cover_url}

    # === RUST DELEGATION (сложные запросы) ===
    @staticmethod
    async def search(
        query: Optional[str] = None, date_from: Optional[datetime] = None,
        tag: Optional[str] = None, page: int = 1, limit: int = 20,
        lat: Optional[float] = None, lon: Optional[float] = None,
        radius_km: Optional[float] = None
    ) -> PageResponse[EventBriefOut]:
        params = SearchIn(
            query=query,
            date_from=date_from.isoformat() if date_from else None,
            tag=tag, lat=lat, lon=lon, radius_km=radius_km,
            page=page, limit=limit
        )
        return await EventRepo.rust.search(params)