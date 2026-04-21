from sqlalchemy import String, ForeignKey
from sqlalchemy.orm import Mapped, mapped_column, relationship
from base import Base, TimestampMixin

class Channel(Base, TimestampMixin):
    __tablename__ = "channels"
    
    id: Mapped[int] = mapped_column("channel_id", primary_key=True, autoincrement=True)
    owner_id: Mapped[int] = mapped_column(
        ForeignKey("users.user_id", ondelete="SET NULL"),
        nullable=True,
        index=True
    )
    title: Mapped[str] = mapped_column(String(255), nullable=False)
    description: Mapped[str | None] = mapped_column(String, nullable=True)
    avatar_url: Mapped[str | None] = mapped_column(String, nullable=True)
    status: Mapped[str] = mapped_column(String(50), default="active")
    
    # Relationships
    owner: Mapped["User"] = relationship("User", back_populates="channels")  # type: ignore
    events: Mapped[list["Event"]] = relationship(  # type: ignore
        "Event", back_populates="channel", lazy="selectin"
    )