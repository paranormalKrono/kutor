use redis::AsyncCommands;
use serde::{de::DeserializeOwned, Serialize};
use tracing::{error, warn};

use crate::{app::AppResult, AppState};

fn calc_geo_boost(
    user_lat: f64,
    user_lon: f64,
    venue_lat: Option<f64>,
    venue_lon: Option<f64>,
) -> f64 {
    match (venue_lat, venue_lon) {
        (Some(vlat), Some(vlon)) => {
            let d = haversine(user_lat, user_lon, vlat, vlon);
            if d < 5.0 {
                0.3
            } else if d < 20.0 {
                0.15
            } else {
                0.0
            }
        }
        _ => 0.1,
    }
}

fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0;
    let (dlat, dlon) = ((lat2 - lat1).to_radians(), (lon2 - lon1).to_radians());
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    r * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())
}

/// Универсальный кэш-обёртка:
/// 1. Пытается прочитать из Redis
/// 2. Если промах — вызывает fallback
/// 3. Пишет результат в кэш (ошибка записи не ломает запрос)
///
/// TTL в секундах. Ключ должен быть уникальным для набора параметров.
pub async fn cached<T, F, Fut>(
    app: &AppState,
    key: &str,
    ttl_seconds: u64,
    fallback: F,
) -> AppResult<T>
where
    T: Serialize + DeserializeOwned + Clone,
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = AppResult<T>>,
{
    // 1. Try Redis (ошибка чтения ≠ провал)
    if let Ok(mut conn) = app.redis.get().await {
        match conn.get::<_, String>(key).await {
            Ok(val) => {
                if let Ok(parsed) = serde_json::from_str(&val) {
                    return Ok(parsed);
                }
                warn!("Cache miss: failed to parse key={}", key);
            }
            Err(e) => warn!("Cache read error key={}: {}", key, e),
        }
    }

    // 2. Miss → fallback
    let result: T = fallback().await?;

    // 3. Write cache (ошибка записи ≠ провал, но логируем)
    if let Ok(mut conn) = app.redis.get().await {
        match serde_json::to_string(&result) {
            Ok(serialized) => {
                // Явный тип () для set_ex
                if let Err(e) = conn.set_ex::<_, _, ()>(key, serialized, ttl_seconds).await {
                    warn!("Cache write error key={}: {}", key, e);
                }
            }
            Err(e) => {
                error!("Cache serialization error key={}: {}", key, e);
            }
        }
    }

    Ok(result)
}

/// Генерация детерминированного ключа кэша (не зависит от порядка полей)
#[macro_export]
macro_rules! cache_key {
    ($prefix:expr, $($field:expr),*) => {{
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        $(hasher.update(format!("{:?}", $field).as_bytes());)*
        format!("{}:{}", $prefix, hex::encode(hasher.finalize()))
    }};
}
