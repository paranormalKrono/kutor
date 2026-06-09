# src/api/auth.py
from fastapi import APIRouter, Depends, HTTPException, status
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from src.database import get_db
from src.models.user import User
from src.schemas.auth import RegisterIn, LoginIn, RefreshIn, TokenOut
from src.services.auth_service import AuthService

router = APIRouter(prefix="/auth", tags=["authentication"])


@router.post("/register", response_model=TokenOut, status_code=201)
async def register(data: RegisterIn, db: AsyncSession = Depends(get_db)):
    if await AuthService.get_user_by_email(db, data.email):
        raise HTTPException(status_code=400, detail="Email already registered")
    
    # Опционально: проверка уникальности handle
    # handle_exists = await db.execute(select(User).where(User.handle == data.handle))
    # if handle_exists.scalar_one_or_none(): raise HTTPException(400, "Handle taken")

    user = await AuthService.create_user(db, data)
    return AuthService.create_tokens(user.id, user.handle)


@router.post("/login", response_model=TokenOut)
async def login(data: LoginIn, db: AsyncSession = Depends(get_db)):
    user = await AuthService.authenticate(db, data.email, data.password)
    return AuthService.create_tokens(user.id, user.handle)


@router.post("/refresh", response_model=TokenOut)
async def refresh_token(data: RefreshIn, db: AsyncSession = Depends(get_db)):
    payload = await AuthService.verify_refresh_token(data.refresh_token)
    user_id = payload.get("sub")
    
    # Проверяем, что пользователь всё ещё существует
    result = await db.execute(select(User).where(User.id == user_id))
    user = result.scalar_one_or_none()
    if not user:
        raise HTTPException(status_code=401, detail="User not found or deactivated")
        
    return AuthService.create_tokens(user.id, user.handle)