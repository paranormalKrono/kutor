// rust_engine/src/parsers.rs
use crate::{app::app_error::AppResult, workers::types::ParsedEvent};

pub mod kudago;
pub mod mock;

#[async_trait::async_trait]
pub trait EventParser: Send + Sync {
    fn supports(&self, url: &str) -> bool;
    async fn parse(&self, url: &str) -> AppResult<ParsedEvent>;
}

/// Роутер: выбирает парсер по URL
/// Принимает инстансы парсеров, чтобы не создавать клиент каждый раз
pub async fn parse_url(
    kudago: &kudago::KudagoParser,
    mock: &mock::MockParser,
    url: &str,
) -> AppResult<ParsedEvent> {
    if kudago.supports(url) {
        kudago.parse(url).await
    } else {
        mock.parse(url).await
    }
}
