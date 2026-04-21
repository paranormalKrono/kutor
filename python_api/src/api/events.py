# src/api/events.py
from datetime import datetime
from typing import Optional

from fastapi import APIRouter, Depends, HTTPException, Query, status
from sqlalchemy.ext.asyncio import AsyncSession

from src.auth import get_current_user, TokenPayload
from src.database import get_db
from src.repos.event_repo import EventRepo
from src.schemas.event import (
    CommentCreateIn, CommentOut, EventCreateIn, EventOut,
    LogInteractionIn, CoverUpdateIn, EventBriefOut
)
from src.utils.pagination import PaginationParams, PageResponse

router = APIRouter(prefix="/events", tags=["events"])

@router.post("/", status_code=201)
async def create_event(
    data: EventCreateIn,
    user: TokenPayload = Depends(get_current_user),
    db: AsyncSession = Depends(get_db)
) -> dict[str, int]:
    return await EventRepo.create(db, user.sub, data)

@router.get("/", response_model=PageResponse[EventOut])
async def list_events(
    date_from: Optional[datetime] = None,
    pagination: PaginationParams = Depends(),
    db: AsyncSession = Depends(get_db)
):
    return await EventRepo.get_active_paginated(db, pagination.page, pagination.limit, date_from)

@router.get("/search", response_model=PageResponse[EventBriefOut])
async def search_events(
    q: Optional[str] = None,
    date_from: Optional[datetime] = None,
    tag: Optional[str] = None,
    pagination: PaginationParams = Depends(),
):
    # Делегируем в Rust
    return await EventRepo.search(
        query=q, date_from=date_from, tag=tag,
        page=pagination.page, limit=pagination.limit
    )

@router.post("/{event_id}/comments", status_code=201, response_model=CommentOut)
async def add_comment(
    event_id: int,
    data: CommentCreateIn,
    user: TokenPayload = Depends(get_current_user),
    db: AsyncSession = Depends(get_db)
):
    if data.author_id != user.sub:
        raise HTTPException(status_code=403, detail="Can only comment as yourself")
    return await EventRepo.add_comment(db, event_id, data.author_id, data.content, data.parent_id)

@router.post("/{event_id}/log")
async def log_action(
    event_id: int,
    data: LogInteractionIn,
    db: AsyncSession = Depends(get_db)
):
    return await EventRepo.log_interaction(db, data.user_id, event_id, data.action, data.rating)

@router.put("/{event_id}/cover")
async def update_event_cover(
    event_id: int,
    data: CoverUpdateIn,
    user: TokenPayload = Depends(get_current_user),
    db: AsyncSession = Depends(get_db)
):
    return await EventRepo.set_cover(db, event_id, data.file_url, user.sub)