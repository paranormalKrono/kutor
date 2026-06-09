use ndarray::Array1;
use pgvector::Vector;

// Структура для хранения матрицы прототипов в памяти (для скорости)
pub struct HopfieldMemory {
    // Матрица P: строки - прототипы, столбцы - измерения
    // Размер: [N_prototypes, D]
    prototypes: Array1<Vector>,
    beta: f32, // Температура (sharpness of softmax)
}

impl HopfieldMemory {
    pub fn new(prototypes: Vec<Vector>, beta: f32) -> Self {
        Self {
            prototypes: Array1::from_vec(prototypes),
            beta,
        }
    }

    /// 🔥 ЯДРО ХОПФИЛДА: Очистка вектора пользователя
    /// x_in: "Грязный" вектор (с шумом случайных кликов)
    /// x_out: "Чистый" вектор (проекция на ближайший аттрактор)
    pub fn retrieve(&self, x_in: &Vector) -> Vector {
        let x_arr = Array1::from_vec(x_in.as_slice().to_vec());

        // 1. Вычисляем сродство (Affinity) со всеми прототипами
        // A_i = P_i dot x_in
        let mut affinities = Vec::new();
        let mut sum_exp = 0.0;

        for p in self.prototypes.iter() {
            let p_arr = Array1::from_vec(p.as_slice().to_vec());
            let score = x_arr.dot(&p_arr); // Скалярное произведение

            // Softmax шаг 1: exp(beta * score)
            let exp_score = (self.beta * score).exp();
            affinities.push((p.clone(), exp_score));
            sum_exp += exp_score;
        }

        // 2. Взвешенная сумма прототипов
        let mut x_out = Array1::zeros(32);

        for (p_vec, weight) in affinities {
            let p_arr = Array1::from_vec(p_vec.as_slice().to_vec());
            // Нормализованный вес
            let w_norm = weight / sum_exp;
            x_out += &(&p_arr * w_norm);
        }

        // 3. Нормализация результата
        let norm = x_out.dot(&x_out).sqrt();
        if norm > 1e-6 {
            x_out = x_out / norm;
        }

        Vector::from(x_out.to_vec())
    }
}
