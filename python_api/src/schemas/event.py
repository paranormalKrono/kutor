# src/schemas/event.py
from pydantic import BaseModel, Field, ConfigDict
from datetime import datetime
from typing import List, Optional

class EventCreateIn(BaseModel):
    model_config = ConfigDict(from_attributes=True)
    channel_id: int = Field(..., gt=0)
    venue_id: Optional[int] = Field(None, gt=0)
    title: str = Field(..., min_length=1, max_length=255)
    description: Optional[str] = Field(None, max_length=5000)
    is_series: bool = False
    start_at: datetime
    end_at: Optional[datetime] = None

class EventOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)
    event_id: int
    title: str
    start_at: datetime
    channel_name: Optional[str] = None

class CommentCreateIn(BaseModel):
    author_id: int = Field(..., gt=0)
    content: str = Field(..., min_length=1, max_length=2000)
    parent_id: Optional[int] = Field(None, gt=0)

class CommentOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)
    comment_id: int
    author_id: int
    content: str
    depth: int
    created_at: datetime

class LogInteractionIn(BaseModel):
    user_id: int = Field(..., gt=0)
    action: str = Field(..., min_length=3, max_length=50)
    rating: Optional[int] = Field(None, ge=1, le=5)
    
# В конец файла
class EventBriefOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)
    event_id: int
    title: str
    cover_url: Optional[str] = None
    start_at: datetime
    channel_name: Optional[str] = None
    tags: Optional[List[str]] = None

class CoverUpdateIn(BaseModel):
    file_url: str = Field(..., max_length=500)