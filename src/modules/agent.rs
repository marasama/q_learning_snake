use rand::random_range;

use crate::modules::environment::Actions;

#[derive(Clone)]
pub struct QTable {
    table: Vec<f32>,
    pub learning_rate: f32,
    pub lr_str: String,
    pub epsilon: f32,
    pub eps_str: String,
    pub min_epsilon: f32,
    pub eps_decay: f32,
    pub eps_dec_str: String,
    pub m_eps_str: String,
    pub gamma: f32,
    pub gamma_str: String,
    pub g_app_rew: f32,
    pub g_rew_str: String,
    pub r_app_rew: f32,
    pub r_rew_str: String,
    pub death_rew: f32,
    pub d_rew_str: String,
    pub step_rew: f32,
    pub s_rew_str: String,
    states: usize,
    actions: usize,
}

impl QTable {
    pub fn new(
        learning_rate: f32,
        epsilon: f32,
        min_epsilon: f32,
        eps_decay: f32,
        gamma: f32,
        states: usize,
        actions: usize,
        // G_APP, R_APP, DEATH, STEP
        rewards: (f32, f32, f32, f32),
    ) -> Self {
        let table: Vec<f32> = vec![0.; states * actions];
        Self {
            lr_str: learning_rate.to_string(),
            eps_str: epsilon.to_string(),
            m_eps_str: min_epsilon.to_string(),
            eps_dec_str: eps_decay.to_string(),
            gamma_str: gamma.to_string(),
            g_rew_str: rewards.0.to_string(),
            r_rew_str: rewards.1.to_string(),
            d_rew_str: rewards.2.to_string(),
            s_rew_str: rewards.3.to_string(),
            g_app_rew: rewards.0,
            r_app_rew: rewards.1,
            death_rew: rewards.2,
            step_rew: rewards.3,
            table,
            learning_rate,
            epsilon,
            min_epsilon,
            eps_decay,
            gamma,
            states,
            actions,
        }
    }

    pub fn get_q(&self, state: usize, action: usize) -> f32 {
        self.table[state * self.actions + action]
    }

    pub fn set_q(&mut self, state: usize, action: usize, q_val: f32) {
        self.table[state * self.actions + action] = q_val;
    }

    pub fn choose_action(&self, state: usize) -> Actions {
        let first = state * self.actions;
        let acts = &self.table[first..=first + 3];
        //let zort = acts.g_app_rew;

    },
}
