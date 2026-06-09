from pydantic import BaseModel, Field, ConfigDict
from typing import Optional
from datetime import datetime

class ChannelCreateIn(BaseModel):
    title: str = Field(..., min_length=3, max_length=100)
    description: Optional[str] = Field(None, max_length=500)
    avatar_url: Optional[str] = None

class ChannelUpdateIn(BaseModel):
    title: Optional[str] = Field(None, min_length=3, max_length=100)
    description: Optional[str] = Field(None, max_length=500)
    avatar_url: Optional[str] = None
    status: Optional[str] = Field(None, pattern="^(active|archived|banned)$")

class ChannelOut(BaseModel):
    model_config = ConfigDict(from_attributes=True)
    id: int
    owner_id: int
    title: str
    description: Optional[str]
    avatar_url: Optional[str]
    status: str
    created_at: datetime