# src/api/media.py
import uuid
from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy import select

from src.database import get_db
from src.auth import get_current_user, TokenPayload
from src.schemas.media import GenerateUploadUrlIn, UploadUrlOut, MediaCommitIn, MediaOut
from src.services.s3_service import S3Service
from src.models.media import MediaAsset  # Убедись, что модель импортирована
from src.repos.media_repo import MediaRepo # См. ниже

router = APIRouter(prefix="/media", tags=["media"])

@router.post("/upload-url", response_model=UploadUrlOut)
async def get_upload_url(
    data: GenerateUploadUrlIn,
    user: TokenPayload = Depends(get_current_user)
):
    """
    Шаг 1: Получаем ссылку для загрузки.
    Файл еще не в базе, только готовим место в S3.
    """
    # Генерируем уникальный ключ, чтобы не перезаписать чужие файлы
    # Формат: {entity_type}/{entity_id}/{uuid}.{ext}
    ext = data.mime_type.split('/')[-1]
    storage_key = f"{data.entity_type}/{data.entity_id}/{uuid.uuid4()}.{ext}"
    
    upload_url = S3Service.generate_presigned_url(storage_key, data.mime_type)
    public_url = S3Service.get_public_url(storage_key)
    
    return UploadUrlOut(
        upload_url=upload_url,
        file_url=public_url,
        storage_key=storage_key
    )

@router.post("/commit", response_model=MediaOut, status_code=201)
async def commit_media(
    data: MediaCommitIn,
    db: AsyncSession = Depends(get_db),
    user: TokenPayload = Depends(get_current_user)
):
    """
    Шаг 2: После загрузки в S3, сохраняем метаданные в БД.
    """
    # Здесь должна быть проверка прав: может ли этот юзер добавлять медиа к этому entity_id?
    # Для MVP пропускаем, в проде: if not can_edit(user, data.entity_type, data.entity_id): raise 403
    
    media = await MediaRepo.create(db, data.model_dump())
    return media

@router.get("/{entity_type}/{entity_id}", response_model=list[MediaOut])
async def get_media_list(
    entity_type: str,
    entity_id: int,
    db: AsyncSession = Depends(get_db)
):
    """Получить список медиа для сущности (например, галерея события)"""
    return await MediaRepo.get_by_entity(db, entity_type, entity_id)