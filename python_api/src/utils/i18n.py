from typing import Optional

SUPPORTED_LANGS = {"ru", "en", "de", "es", "fr"}

def resolve_lang(accept_language: Optional[str]) -> str:
    """Парсит заголовок Accept-Language и возвращает поддерживаемый код."""
    if not accept_language:
        return "ru"
    
    # Пример: "ru-RU,ru;q=0.9,en;q=0.8"
    for part in accept_language.split(","):
        lang = part.strip().split(";")[0].split("-")[0].lower()
        if lang in SUPPORTED_LANGS:
            return lang
    return "ru"  # Fallback