# src/models/comment.py
from datetime import datetime, timezone
from typing import Optional

from sqlalchemy import String, ForeignKey, Text, Integer, DateTime
from sqlalchemy.orm import Mapped, mapped_column, relationship

from src.models.base import Base, TimestampMixin


class Comment(Base, TimestampMixin):
    __tablename__ = "comments"
    
    id: Mapped[int] = mapped_column("comment_id", primary_key=True, autoincrement=True)
    author_id: Mapped[int] = mapped_column(ForeignKey("users.user_id", ondelete="CASCADE"), index=True)
    event_id: Mapped[int] = mapped_column(ForeignKey("events.event_id", ondelete="CASCADE"), index=True)
    parent_id: Mapped[Optional[int]] = mapped_column(
        ForeignKey("comments.comment_id", ondelete="CASCADE"), nullable=True
    )
    content: Mapped[str] = mapped_column(Text, nullable=False)
    depth: Mapped[int] = mapped_column(Integer, default=0)

    # Отношения (строковые имена избегают циклических импортов)
    author = relationship("User", back_populates="comments")  # type: ignore
    event = relationship("Event", back_populates="comments")  # type: ignore
    parent = relationship("Comment", remote_side=[id], backref="replies")  # type: ignore