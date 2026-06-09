from sqlalchemy import String
from sqlalchemy.orm import Mapped, mapped_column, relationship
from base import Base, TimestampMixin

class User(Base, TimestampMixin):
    __tablename__ = "users"
    
    id: Mapped[int] = mapped_column("user_id", primary_key=True, autoincrement=True)
    email: Mapped[str] = mapped_column(String(255), unique=True, nullable=False, index=True)
    handle: Mapped[str] = mapped_column(String(100), unique=True, nullable=False, index=True)
    password_hash: Mapped[str] = mapped_column(String(255), nullable=False)
    
    # Relationships
    channels: Mapped[list["Channel"]] = relationship(  # type: ignore
        "Channel", back_populates="owner", lazy="selectin"
    )
    
    def __repr__(self) -> str:
        return f"<User(id={self.id}, handle='{self.handle}')>"