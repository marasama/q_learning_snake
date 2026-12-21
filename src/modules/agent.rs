use matrix::matrix::Matrix;

#[derive(Clone)]
pub struct QTable {
    table: Matrix<f32>,
    pub learning_rate: f32,
    pub lr_str: String,
    pub epsilon: f32,
    pub eps_str: String,
    pub min_epsilon: f32,
    pub eps_decay: f32,
    pub eps_dec_str: String,
    pub m_eps_str: String,
    states: usize,
    actions: usize,
}

impl QTable {
    pub fn new(
        learning_rate: f32,
        epsilon: f32,
        min_epsilon: f32,
        eps_decay: f32,
        states: usize,
        actions: usize,
    ) -> Self {
        let table: Matrix<f32> = Matrix {
            data: Vec::with_capacity(states * actions),
            rows: states,
            cols: actions,
        };
        Self {
            lr_str: learning_rate.to_string(),
            eps_str: epsilon.to_string(),
            m_eps_str: min_epsilon.to_string(),
            eps_dec_str: eps_decay.to_string(),
            table,
            learning_rate,
            epsilon,
            min_epsilon,
            eps_decay,
            states,
            actions,
        }
    }
}
