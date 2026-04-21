from typing import Tuple, TypeVar, Generic, List, Any
from pydantic import BaseModel
from fastapi import Query
from sqlalchemy import func, Select, select
from sqlalchemy.ext.asyncio import AsyncSession

T = TypeVar("T")

class PageResponse(BaseModel, Generic[T]):
    items: List[T]
    total: int
    page: int
    limit: int
    has_next: bool
    has_prev: bool

    @classmethod
    def create(cls, items: List[T], total: int, page: int, limit: int) -> "PageResponse[T]":
        return cls(
            items=items,
            total=total,
            page=page,
            limit=limit,
            has_next=(page * limit) < total,
            has_prev=page > 1
        )

class PaginationParams:
    def __init__(
        self,
        page: int = Query(1, ge=1, description="Номер страницы"),
        limit: int = Query(20, ge=1, le=100, description="Элементов на странице")
    ):
        self.page = page
        self.limit = limit
        self.offset = (page - 1) * limit

async def paginate_query(
    db: AsyncSession,
    stmt: Select,
    page: int,
    limit: int
) -> Tuple[List[Any], int]:
    """Выполняет запрос с пагинацией и возвращает (rows, total_count)"""
    # 1. Безопасный подсчёт total через subquery
    count_stmt = select(func.count()).select_from(stmt.subquery())
    total_result = await db.execute(count_stmt)
    total = total_result.scalar() or 0

    # 2. Данные с offset/limit
    data_stmt = stmt.offset((page - 1) * limit).limit(limit)
    rows_result = await db.execute(data_stmt)
    
    return list(rows_result.all()), total