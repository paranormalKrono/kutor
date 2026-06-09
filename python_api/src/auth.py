from datetime import datetime, timedelta, timezone
from typing import Annotated, Optional
from fastapi import Depends, HTTPException, status
from fastapi.security import HTTPBearer, HTTPAuthorizationCredentials
from jose import jwt, JWTError
from pydantic import BaseModel

from src.config import get_settings

settings = get_settings()
security = HTTPBearer()

class TokenPayload(BaseModel):
    sub: int  # user_id
    handle: str
    exp: datetime

# src/auth.py (заменить только эту функцию)
from datetime import timedelta

def create_access_token(
    user_id: int, 
    handle: str, 
    expires_delta: timedelta, 
    token_type: str = "access"
) -> str:
    from src.config import get_settings
    from jose import jwt
    from datetime import datetime, timezone

    settings = get_settings()
    expire = datetime.now(timezone.utc) + expires_delta
    payload = {
        "sub": user_id,
        "handle": handle,
        "exp": expire,
        "token_type": token_type,
        "aud": "kutor-api"
    }
    return jwt.encode(payload, settings.JWT_SECRET, algorithm=settings.JWT_ALGORITHM)

async def get_current_user(
    creds: Annotated[HTTPAuthorizationCredentials, Depends(security)]
) -> TokenPayload:
    try:
        payload = jwt.decode(
            creds.credentials,
            settings.JWT_SECRET,
            algorithms=[settings.JWT_ALGORITHM],
            options={"verify_exp": True, "verify_aud": False}
        )
        return TokenPayload(**payload)
    except JWTError:
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Invalid or expired token",
            headers={"WWW-Authenticate": "Bearer"},
        )

async def require_channel_owner(
    user: Annotated[TokenPayload, Depends(get_current_user)],
    channel_id: int,
    # В проде: здесь нужен async-запрос к БД через репозиторий
    # Для MVP используем заглушку — в реальном коде заменить на:
    # from src.repos import ChannelRepo
    # if not await ChannelRepo.is_owner(db, channel_id, user.sub): ...
) -> None:
    # Заглушка: в проде проверять через БД
    if user.sub != 1 and user.handle != "admin":  # type: ignore
        raise HTTPException(
            status_code=status.HTTP_403_FORBIDDEN,
            detail="Channel access denied"
        )