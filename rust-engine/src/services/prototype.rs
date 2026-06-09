// rust_engine/src/services/prototype.rs
use crate::app::app_error::AppResult;
use crate::db::PrototypeRepo;
use crate::types::ids::*;

#[derive(Clone)]
pub struct PrototypeService {
    repo: PrototypeRepo,
}

impl PrototypeService {
    pub fn new(repo: PrototypeRepo) -> Self {
        Self { repo }
    }

    /// Получение прототипа пользователя (для отладки/аналитики)
    /// SQL: get_user_prototype.sql
    /// - SELECT vector FROM user_prototypes WHERE user_id=$1
    pub async fn get_for_user(&self, user_id: UserId) -> AppResult<Vec<f32>> {
        // TODO: self.repo.get_prototype(user_id) → Result<Vec<f32>, RepoError>
        todo!()
    }

    /// Пересчёт прототипов (ночной джоб)
    /// - Запуск K-Means на user_vectors
    /// - UPDATE prototypes SET vector=$1 WHERE id=$2
    pub async fn recalculate_all(&self) -> AppResult<()> {
        // TODO:
        // 1. Fetch all active user_vectors
        // 2. Run clustering (K-Means) → new prototype vectors
        // 3. Upsert into prototypes table
        // 4. Invalidate Hopfield cache in Redis
        todo!()
    }
}
