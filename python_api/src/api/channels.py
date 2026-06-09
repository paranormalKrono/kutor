from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy.ext.asyncio import AsyncSession

from src.database import get_db
from src.auth import get_current_user, TokenPayload
from src.schemas.channel import ChannelCreateIn, ChannelUpdateIn, ChannelOut
from src.repos.channel_repo import ChannelRepo

router = APIRouter(prefix="/channels", tags=["channels"])

@router.post("/", response_model=ChannelOut, status_code=201)
async def create_channel(
    data: ChannelCreateIn,
    user: TokenPayload = Depends(get_current_user),
    db: AsyncSession = Depends(get_db)
):
    """Создаёт канал и привязывает его к текущему пользователю."""
    return await ChannelRepo.create(db, user.sub, data)

@router.get("/{channel_id}", response_model=ChannelOut)
async def get_channel(channel_id: int, db: AsyncSession = Depends(get_db)):
    """Публичный просмотр канала."""
    channel = await ChannelRepo.get_by_id(db, channel_id)
    if not channel:
        raise HTTPException(status_code=status.HTTP_404_NOT_FOUND, detail="Channel not found")
    return channel

@router.patch("/{channel_id}", response_model=ChannelOut)
async def update_channel(
    channel_id: int,
    data: ChannelUpdateIn,
    user: TokenPayload = Depends(get_current_user),
    db: AsyncSession = Depends(get_db)
):
    """Обновляет канал. Только владелец может менять."""
    channel = await ChannelRepo.get_by_id(db, channel_id)
    if not channel or channel.owner_id != user.sub:
        raise HTTPException(status_code=status.HTTP_403_FORBIDDEN, detail="Channel access denied")
        
    return await ChannelRepo.update(db, channel_id, data)