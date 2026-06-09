from typing import Optional
from sqlalchemy import select, update
from sqlalchemy.ext.asyncio import AsyncSession
from fastapi import HTTPException, status

from src.models.channel import Channel
from src.schemas.channel import ChannelCreateIn, ChannelUpdateIn

class ChannelRepo:
    @staticmethod
    async def create(db: AsyncSession, owner_id: int, data: ChannelCreateIn) -> Channel:
        channel = Channel(owner_id=owner_id, **data.model_dump())
        db.add(channel)
        await db.commit()
        await db.refresh(channel)
        return channel

    @staticmethod
    async def get_by_id(db: AsyncSession, channel_id: int) -> Optional[Channel]:
        result = await db.execute(select(Channel).where(Channel.id == channel_id))
        return result.scalar_one_or_none()

    @staticmethod
    async def update(db: AsyncSession, channel_id: int, data: ChannelUpdateIn) -> Channel:
        channel = await ChannelRepo.get_by_id(db, channel_id)
        if not channel:
            raise HTTPException(status_code=status.HTTP_404_NOT_FOUND, detail="Channel not found")
        
        # Обновляем только переданные поля
        for key, value in data.model_dump(exclude_unset=True).items():
            setattr(channel, key, value)
            
        await db.commit()
        await db.refresh(channel)
        return channel