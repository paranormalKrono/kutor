use ndarray::Array1;
use pgvector::Vector;
use sqlx::PgPool;
use tracing::instrument;

pub mod hopfield;

// НЕЛЬЗЯ:
// let result = heavy_math_calculation().await; // Блокирует рантайм
//
// НУЖНО:
// let result = tokio::task::spawn_blocking(|| {
//     // Этот код выполнится в отдельном потоке CPU, не мешая веб-серверу
//     heavy_math_calculation()
// }).await?;

/// Сервис рекомендаций
pub struct RecommenderService {
    pool: PgPool,
    learning_rate: f32, // α: скорость адаптации профиля (обычно 0.05–0.15)
}

impl RecommenderService {
    pub fn new(pool: PgPool, learning_rate: f32) -> Self {
        Self {
            pool,
            learning_rate,
        }
    }

    ///  ДИНАМИКА: Обновление вектора пользователя при взаимодействии
    /// Формула: u_new = normalize(u_old + α * w * (v_event - u_old))
    #[instrument(skip(self), fields(user_id = %user_id))]
    pub async fn update_preference(
        &self,
        user_id: UserId,
        event_vector: &Vector,
        interaction_weight: f32,
    ) -> Result<(), ServiceError> {
        // 1. Загружаем текущий профиль
        let current_vec: Option<Vector> =
            sqlx::query_scalar("SELECT preference_vector FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?;

        let u_old = current_vec.ok_or(ServiceError::UserNotFound(user_id))?;

        // 2. Векторная математика на ndarray
        let u_old_arr = Array1::from_vec(u_old.as_slice().to_vec());
        let v_event_arr = Array1::from_vec(event_vector.as_slice().to_vec());

        // Δ = v_event - u_old
        let delta = &v_event_arr - &u_old_arr;
        // u_new = u_old + α * w * Δ
        let u_new = &u_old_arr + &(&delta * (self.learning_rate * interaction_weight));

        // 3. L2-нормализация (критично для косинусного сходства)
        let norm = u_new.dot(&u_new).sqrt();
        let u_norm = if norm > 1e-6 { &u_new / norm } else { u_new };

        // 4. Сохраняем обратно в БД
        let updated_vec = Vector::from(u_norm.to_vec());
        sqlx::query("UPDATE users SET preference_vector = $1, updated_at = NOW() WHERE id = $2")
            .bind(&updated_vec)
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        // 5. Логируем взаимодействие
        sqlx::query(
            "INSERT INTO user_interactions (user_id, event_id, weight) VALUES ($1, $2, $3)
             ON CONFLICT (user_id, event_id) DO UPDATE SET weight = user_interactions.weight + $3",
        )
        .bind(user_id)
        .bind(event_vector) // placeholder, в реальности нужен event_id
        .bind(interaction_weight)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 🔍 ПОИСК: Получение рекомендаций через HNSW + косинусное расстояние
    #[instrument(skip(self), fields(user_id = %user_id))]
    pub async fn get_recommendations(
        &self,
        user_id: UserId,
        limit: usize,
        exclude_ids: &[Uuid],
    ) -> Result<Vec<EventBrief>, ServiceError> {
        let user_vec: Vector =
            sqlx::query_scalar("SELECT preference_vector FROM users WHERE id = $1")
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await?
                .ok_or(ServiceError::UserNotFound(user_id))?;

        // Формируем безопасный SQL с параметризованным исключением
        let exclude_clause = if exclude_ids.is_empty() {
            String::new()
        } else {
            "AND id <> ALL($3::uuid[])".to_string()
        };

        let query = format!(
            "SELECT id, title, vector FROM events
             WHERE status = 'active'
             AND id NOT IN (SELECT event_id FROM user_interactions WHERE user_id = $1)
             {}
             ORDER BY vector <=> $2 ASC
             LIMIT $4",
            exclude_clause
        );

        let events = sqlx::query_as::<_, EventBrief>(&query)
            .bind(user_id)
            .bind(&user_vec)
            .bind(exclude_ids)
            .bind(limit as i64)
            .fetch_all(&self.pool)
            .await?;

        Ok(events)
    }

    /// 🏗 Вспомогательный метод: Вычисление вектора события из тегов
    pub async fn compute_event_vector(&self, tag_ids: &[Uuid]) -> Result<Vector, ServiceError> {
        if tag_ids.is_empty() {
            return Ok(Vector::from(vec![0.0; 32]));
        }

        // Загружаем векторы тегов
        let tag_vectors: Vec<Vector> =
            sqlx::query_scalar("SELECT vector FROM tags WHERE id = ANY($1::uuid[])")
                .bind(tag_ids)
                .fetch_all(&self.pool)
                .await?;

        // Усредняем (простая агрегация, можно усложнить взвешиванием)
        let mut sum = Array1::zeros(32);
        for tv in &tag_vectors {
            sum += &Array1::from_vec(tv.as_slice().to_vec());
        }
        let mean = sum / tag_vectors.len() as f32;

        // Нормализуем
        let norm = mean.dot(&mean).sqrt();
        let final_vec = if norm > 1e-6 { &mean / norm } else { mean };

        Ok(Vector::from(final_vec.to_vec()))
    }
}

use crate::{services::service_error::ServiceError, types::ids::UserId};

pub const VECTOR_DIM: usize = 32;

// ================= RECOMMENDER LAYER (математика + оркестрация) =================

pub struct Recommender {
    learning_rate: f32,
    hopfield_beta: f32,
}

impl Recommender {
    pub fn new(learning_rate: f32, hopfield_beta: f32) -> Self {
        Self {
            learning_rate,
            hopfield_beta,
        }
    }

    /// 🔥 Динамика: обновление профиля пользователя
    #[instrument(skip(self, user_repo, event_repo))]
    pub async fn update_profile(
        &self,
        user_repo: &UserRepo,
        event_repo: &EventRepo,
        user_id: i64,
        event_id: i64,
        weight: f32,
    ) -> Result<(), ServiceError> {
        let u_old = user_repo.get_preference_vector(user_id).await?;
        let v_event = event_repo.get_vector(event_id).await?;

        let u_arr = Array1::from_vec(u_old.as_slice().to_vec());
        let v_arr = Array1::from_vec(v_event.as_slice().to_vec());

        // Δ = v - u
        let delta = &v_arr - &u_arr;
        // u_new = u + α * w * Δ
        let u_new = &u_arr + &(&delta * (self.learning_rate * weight));

        // L2-нормализация
        let norm = u_new.dot(&u_new).sqrt();
        let u_norm = if norm > 1e-6 { &u_new / norm } else { u_new };

        user_repo
            .update_preference_vector(user_id, &Vector::from(u_norm.to_vec()))
            .await
    }

    /// 🧹 Hopfield-очистка: проекция на ближайшие прототипы
    fn hopfield_retrieve(&self, x_in: &Vector, prototypes: &[Vector]) -> Vector {
        let x_arr = Array1::from_vec(x_in.as_slice().to_vec());
        let mut weights = Vec::with_capacity(prototypes.len());
        let mut sum_exp = 0.0;

        for p in prototypes {
            let p_arr = Array1::from_vec(p.as_slice().to_vec());
            let score = x_arr.dot(&p_arr);
            let w = (self.hopfield_beta * score).exp();
            weights.push(w);
            sum_exp += w;
        }

        let mut x_out = Array1::zeros(VECTOR_DIM);
        for (p, w) in prototypes.iter().zip(weights) {
            let p_arr = Array1::from_vec(p.as_slice().to_vec());
            x_out += &(&p_arr * (w / sum_exp));
        }

        let norm = x_out.dot(&x_out).sqrt();
        if norm > 1e-6 {
            x_out = x_out / norm;
        }
        Vector::from(x_out.to_vec())
    }

    /// 🔍 kNN + фильтрация: выдача рекомендаций
    #[instrument(skip(self, user_repo, prototype_repo))]
    pub async fn get_recommendations(
        &self,
        user_repo: &UserRepo,
        prototype_repo: &PrototypeRepo,
        user_id: i64,
        limit: usize,
        exclude_ids: &[i64],
    ) -> Result<Vec<(i64, String)>, ServiceError> {
        let raw_vec = user_repo.get_preference_vector(user_id).await?;
        let prototypes = prototype_repo.get_all().await?;

        // 1. Очистка через Hopfield
        let clean_vec = self.hopfield_retrieve(&raw_vec, &prototypes);

        // 2. kNN поиск в БД (HNSW делает это за O(log N))
        let exclude_clause = if exclude_ids.is_empty() {
            String::new()
        } else {
            "AND id <> ALL($3::bigint[])".to_string()
        };

        let query = format!(
            "SELECT id, title FROM events 
             WHERE status = 'active' 
             AND id NOT IN (SELECT event_id FROM user_interactions WHERE user_id = $1)
             {}
             ORDER BY vector <=> $2 ASC 
             LIMIT $4",
            exclude_clause
        );

        let rows = sqlx::query_as::<_, (i64, String)>(&query)
            .bind(user_id)
            .bind(&clean_vec)
            .bind(exclude_ids)
            .bind(limit as i64)
            .fetch_all(&user_repo.pool)
            .await?;

        Ok(rows)
    }
}
