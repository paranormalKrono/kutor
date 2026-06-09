from sqlalchemy import String, ForeignKey
from sqlalchemy.orm import Mapped, mapped_column
from base import Base, TimestampMixin

class MediaAsset(Base, TimestampMixin):
    """Медиа-файлы (ссылки + метаданные), независимые от событий."""
    __tablename__ = "media_assets"
    
    id: Mapped[int] = mapped_column("media_id", primary_key=True, autoincrement=True)
    entity_type: Mapped[str] = mapped_column(
        String(50), nullable=False, index=True
    )  # 'event', 'comment', 'venue', 'channel'
    entity_id: Mapped[int] = mapped_column(nullable=False, index=True)
    file_type: Mapped[str] = mapped_column(
        String(20), nullable=False
    )  # 'image', 'video', 'audio'
    cdn_url: Mapped[str] = mapped_column(String, nullable=False)
    storage_key: Mapped[str] = mapped_column(String, nullable=False)  # S3 key
    width: Mapped[int | None] = mapped_column(nullable=True)
    height: Mapped[int | None] = mapped_column(nullable=True)
    duration_sec: Mapped[int | None] = mapped_column(nullable=True)
    
    # ⚠️ Нет FK с CASCADE — медиа живёт независимо от события/коммента