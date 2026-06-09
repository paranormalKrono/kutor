# src/repos/media_repo.py
from sqlalchemy import insert, select
from sqlalchemy.ext.asyncio import AsyncSession
from typing import List, Sequence, Dict, Any
from datetime import datetime, timezone


from src.models.media import MediaAsset

class MediaRepo:
    @staticmethod
    async def create(db: AsyncSession, data: Dict[str, Any]) -> MediaAsset:
        """Сохраняет запись о файле в БД"""
        # Добавляем время создания
        data['created_at'] = datetime.now(timezone.utc)
        
        stmt = insert(MediaAsset).values(**data).returning(MediaAsset)
        result = await db.execute(stmt)
        media = result.scalar_one()
        await db.commit()
        return media

    @staticmethod
    async def get_by_entity(db: AsyncSession, entity_type: str, entity_id: int) -> List[MediaAsset]:
        """Получает все медиа для сущности"""
        stmt = (
            select(MediaAsset)
            .where(
                MediaAsset.entity_type == entity_type,
                MediaAsset.entity_id == entity_id
            )
            .order_by(MediaAsset.created_at.desc())
        )
        result = await db.execute(stmt)
        return list(result.scalars().all())