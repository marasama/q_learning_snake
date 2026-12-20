use matrix::matrix::Matrix;

pub struct QTable {
    table: Matrix<f32>,
    learning_rate: f32,
    epsilon: f32,
    min_epsilon: f32,
    states: usize,
    actions: usize,
}

impl QTable {
    pub fn new(
        learning_rate: f32,
        epsilon: f32,
        min_epsilon: f32,
        states: usize,
        actions: usize,
    ) -> Self {
        let table: Matrix<f32> = Matrix {
            data: Vec::with_capacity(states * actions),
            rows: states,
            cols: actions,
        };
        Self {
            table,
            learning_rate,
            epsilon,
            min_epsilon,
            states,
            actions,
        }
    }
}
