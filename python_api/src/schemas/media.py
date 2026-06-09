# src/schemas/media.py
from pydantic import BaseModel, Field
from typing import Optional

class GenerateUploadUrlIn(BaseModel):
    entity_type: str = Field(..., pattern="^(event|channel|venue|comment)$")
    entity_id: int = Field(..., gt=0)
    file_name: str = Field(..., max_length=255)
    mime_type: str = Field(..., pattern="^image/(jpeg|png|webp|gif)|video/mp4$")

class UploadUrlOut(BaseModel):
    upload_url: str
    file_url: str  # Ссылка для публичного доступа
    storage_key: str

class MediaCommitIn(BaseModel):
    entity_type: str
    entity_id: int
    storage_key: str
    file_url: str
    mime_type: str
    width: Optional[int] = None
    height: Optional[int] = None
    duration_sec: Optional[int] = None

class MediaOut(BaseModel):
    id: int
    entity_type: str
    file_url: str
    mime_type: str
    width: Optional[int]
    height: Optional[int]
    created_at: str