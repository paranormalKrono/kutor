from typing import Optional

from pydantic import BaseModel, Field
from sqlalchemy import DateTime, String, ForeignKey, Boolean, Text, Index
from sqlalchemy.orm import Mapped, mapped_column, relationship
from datetime import datetime, timezone
from base import Base, TimestampMixin

class Event(Base, TimestampMixin):
    __tablename__ = "events"
    
    id: Mapped[int] = mapped_column("event_id", primary_key=True, autoincrement=True)
    channel_id: Mapped[int] = mapped_column(
        ForeignKey("channels.channel_id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    venue_id: Mapped[int | None] = mapped_column(
        ForeignKey("venues.venue_id", ondelete="SET NULL"),
        nullable=True
    )
    title: Mapped[str] = mapped_column(String(255), nullable=False, index=True)
    description: Mapped[str | None] = mapped_column(Text, nullable=True)
    cover_url: Mapped[str | None] = mapped_column(String, nullable=True)
    is_series: Mapped[bool] = mapped_column(default=False)
    status_id: Mapped[int] = mapped_column(default=2, index=True)  # 2=published
    
    # Relationships
    channel: Mapped["Channel"] = relationship("Channel", back_populates="events")  # type: ignore
    schedule: Mapped[list["EventSchedule"]] = relationship(  # type: ignore
        "EventSchedule", back_populates="event", lazy="selectin", cascade="all, delete-orphan"
    )
    comments: Mapped[list["Comment"]] = relationship(  # type: ignore
        "Comment", back_populates="event", lazy="dynamic"
    )
    
    __table_args__ = (
        Index("idx_events_status_channel", "status_id", "channel_id"),
    )

class EventSchedule(Base):
    __tablename__ = "eventschedule"
    
    id: Mapped[int] = mapped_column("schedule_id", primary_key=True, autoincrement=True)
    event_id: Mapped[int] = mapped_column(
        ForeignKey("events.event_id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    start_at: Mapped[datetime] = mapped_column(nullable=False, index=True)
    end_at: Mapped[datetime | None] = mapped_column(nullable=True)
    is_past: Mapped[bool] = mapped_column(default=False, index=True)
    
    # Relationships
    event: Mapped["Event"] = relationship("Event", back_populates="schedule")  # type: ignore
    
    __table_args__ = (
        Index("idx_schedule_event_time", "event_id", "start_at"),
        Index("idx_schedule_past_time", "is_past", "start_at"),
    )

class UserEventLog(Base):
    __tablename__ = "usereventlog"
    id: Mapped[int] = mapped_column("log_id", primary_key=True, autoincrement=True)
    user_id: Mapped[int] = mapped_column(ForeignKey("users.user_id"), index=True)
    event_id: Mapped[int] = mapped_column(ForeignKey("events.event_id"), index=True)
    action: Mapped[str] = mapped_column(String(50), nullable=False)
    rating_exp: Mapped[Optional[int]] = mapped_column(nullable=True)
    rating_actual: Mapped[Optional[int]] = mapped_column(nullable=True)
    created_at: Mapped[datetime] = mapped_column(DateTime, default=lambda: datetime.now(timezone.utc))
    
class CoverUpdateIn(BaseModel):
    file_url: str = Field(..., max_length=500)