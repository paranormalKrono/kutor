# src/db/query_registry.py
import re
from pathlib import Path
from typing import Dict, Any, Optional
from sqlalchemy import text, TextClause
from sqlalchemy.ext.asyncio import AsyncSession

class QueryRegistry:
    _instance: Optional["QueryRegistry"] = None
    _queries: Dict[str, TextClause] = {}

    def __init__(self, sql_dir: Path = Path(__file__).parent.parent / "sql"):
        if self._queries:
            return
            
        pattern = re.compile(
            r"^--\s*@([\w_]+)\s*\n(.*?)(?=^--\s*@|$(?!\n))",
            re.MULTILINE | re.DOTALL
        )
        
        for sql_file in sql_dir.glob("*.sql"):
            content = sql_file.read_text(encoding="utf-8")
            for match in pattern.finditer(content):
                name = match.group(1).strip()
                sql = match.group(2).strip()
                if name and sql:
                    self._queries[name] = text(sql)

    async def execute(self, name: str, db: AsyncSession, params: Optional[Dict[str, Any]] = None):
        query = self._queries.get(name)
        if query is None:
            raise KeyError(f"Query '{name}' not found in registry")
        result = await db.execute(query, params or {})
        return result

    @classmethod
    def get(cls) -> "QueryRegistry":
        if cls._instance is None:
            cls._instance = cls()
        return cls._instance