// rust_engine/src/workers/osint_worker.rs
use crate::{
    app::app_error::AppResult,
    services::OsintService,
    types::responses::OsintQueueItem,
    workers::parsers::{kudago::KudagoParser, mock::MockParser, parse_url},
};
use tracing::{error, info, instrument};

pub struct OsintWorker {
    service: OsintService,
    poll_interval: std::time::Duration,
    kudago_parser: KudagoParser,
    mock_parser: MockParser,
}

impl OsintWorker {
    pub fn new(service: OsintService, poll_interval_secs: u64) -> Self {
        Self {
            service,
            poll_interval: std::time::Duration::from_secs(poll_interval_secs),
            kudago_parser: KudagoParser::new(),
            mock_parser: MockParser,
        }
    }

    pub async fn run(self) {
        info!("🔍 OSINT worker started");
        loop {
            if let Err(e) = self.process_batch().await {
                error!("OSINT worker batch error: {}", e);
            }
            tokio::time::sleep(self.poll_interval).await;
        }
    }

    #[instrument(skip(self))]
    async fn process_batch(&self) -> AppResult<()> {
        // Получаем задачи через сервис (или напрямую через repo, если сервис не экспонирует)
        // Вариант А: добавить метод в сервис
        let tasks = self.service.fetch_pending_tasks(10).await?;

        for task in tasks {
            match self.process_task(&task).await {
                Ok(_) => {
                    self.service.mark_task_processed(task.queue_id).await?;
                    info!("✅ Processed OSINT task {}", task.queue_id);
                }
                Err(e) => {
                    error!("❌ Failed task {}: {}", task.queue_id, e);
                    self.service
                        .mark_task_failed(task.queue_id, &e.to_string())
                        .await?;
                }
            }
        }
        Ok(())
    }
    async fn process_task(&self, task: &OsintQueueItem) -> AppResult<()> {
        let parsed = parse_url(&self.kudago_parser, &self.mock_parser, &task.source_url).await?;

        // 2. Обработка через сервис (проверки + БД + кэш)
        let _brief = self.service.process_parsed_event(parsed).await?;

        Ok(())
    }
}
