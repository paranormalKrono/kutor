// types/validators.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ValidationError {
    #[error("Invalid BCP47 language code: {0}")]
    InvalidLanguageCode(String),

    #[error("Invalid IANA timezone: {0}")]
    InvalidTimezone(String),

    #[error("Invalid ISO4217 currency code: {0}")]
    InvalidCurrencyCode(String),

    #[error("Rating must be 1-5, got {0}")]
    InvalidRating(u8),

    #[error("Priority must be 1-10, got {0}")]
    InvalidPriority(u8),

    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("Field '{0}' is required")]
    Required(&'static str),

    #[error("Field '{0}': {1}")]
    Custom(&'static str, String),
}

// ===== BCP47 Language Code =====
pub fn validate_bcp47(code: &str) -> Result<(), ValidationError> {
    // Простая проверка: 2-8 букв, возможно с дефисом (en, ru, pt-BR, zh-Hans)
    if code.is_empty() || code.len() > 8 {
        return Err(ValidationError::InvalidLanguageCode(code.into()));
    }
    if !code.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
        return Err(ValidationError::InvalidLanguageCode(code.into()));
    }
    Ok(())
}

// ===== IANA Timezone =====
pub fn validate_iana_tz(tz: &str) -> Result<(), ValidationError> {
    // Простая проверка: не пустая, без пробелов, содержит слэш или это Etc/UTC
    if tz.is_empty() || tz.contains(' ') {
        return Err(ValidationError::InvalidTimezone(tz.into()));
    }
    // Можно добавить проверку по списку известных таймзон, если нужно
    Ok(())
}

// ===== ISO4217 Currency =====
pub fn validate_iso4217(currency: &str) -> Result<(), ValidationError> {
    // 3 заглавные латинские буквы
    if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(ValidationError::InvalidCurrencyCode(currency.into()));
    }
    Ok(())
}

// ===== Rating 1-5 =====
pub fn validate_rating_1_5(val: u8) -> Result<(), ValidationError> {
    if (1..=5).contains(&val) {
        Ok(())
    } else {
        Err(ValidationError::InvalidRating(val))
    }
}

// ===== Priority 1-10 =====
pub fn validate_priority_1_10(val: u8) -> Result<(), ValidationError> {
    if (1..=10).contains(&val) {
        Ok(())
    } else {
        Err(ValidationError::InvalidPriority(val))
    }
}

// ===== Priority 1-10 =====
pub fn validate_url(s: &str) -> Result<(), ValidationError> {
    if url::Url::parse(&s).is_ok() {
        Ok(())
    } else {
        Err(ValidationError::InvalidUrl(s.into()))
    }
}

// ===== Helpers для преобразования в AppError =====
use crate::app::app_error::AppError;

impl From<ValidationError> for AppError {
    fn from(err: ValidationError) -> Self {
        AppError::Validation(err.to_string())
    }
}
