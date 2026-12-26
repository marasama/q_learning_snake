use core::f32;

use std::path::Path;

use rand::random_range;

use crate::modules::environment::Actions;

const SIGNATURE: &[u8; 4] = b"QTBS";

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

    pub fn choose_action(&self, state: usize, learn: bool) -> Actions {
        //let zort = acts.g_app_rew;
        let r = random_range(0.0..1.0);
        if learn && r < self.epsilon {
            let act = random_range(0..self.actions);
            return Actions::from_index(act);
        }

        let first = state * self.actions;
        let row: &[f32] = &self.table[first..first + 4];
        let max_q = row.iter().fold(f32::NEG_INFINITY, |acc, x| acc.max(*x));

        let mut bests = [0usize; 4];
        let mut count = 0;
        for a in 0..self.actions {
            if (self.get_q(state, a) - max_q).abs() < 1e-6 {
                bests[count] = a;
                count += 1;
            }
        }
        Actions::from_index(bests[random_range(0..count)])
    }

    pub fn update(
        &mut self,
        state: usize,
        action: Actions,
        reward: f32,
        next_state: usize,
        done: bool,
    ) {
        let a = action as usize;

        let old_q = self.get_q(state, a);

        let max_next_q = if done {
            0.0
        } else {
            self.table[next_state * self.actions..next_state * self.actions + 4]
                .iter()
                .fold(f32::NEG_INFINITY, |acc, x| acc.max(*x))
        };

        let target = reward + self.gamma * max_next_q;

        let new_q = old_q + self.learning_rate * (target - old_q);
        self.set_q(state, a, new_q);
    }

    pub fn decay_epsilon(&mut self) {
        self.epsilon = (self.epsilon * self.eps_decay).max(self.min_epsilon);
        self.eps_str = format!("{}", self.epsilon);
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        if let Some(parent) = Path::new(path).parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Couldn't crate the folder {e}"))?;
        }

        let mut buf = Vec::with_capacity(24 + self.table.len() * 4);
        buf.extend_from_slice(SIGNATURE);
        buf.extend_from_slice(&(self.states as u64).to_le_bytes());
        buf.extend_from_slice(&(self.actions as u64).to_le_bytes());
        buf.extend_from_slice(&self.epsilon.to_le_bytes());

        for &val in &self.table {
            buf.extend_from_slice(&val.to_le_bytes());
        }

        std::fs::write(path, &buf).map_err(|e| format!("Couldn't write the file {e}!"))?;
        println!("Saved tabled to {path}!");

        Ok(())
    }

    pub fn load(&mut self, path: &str) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Couldn't read from file {e}!"))?;
        if bytes.len() < 24 || &bytes[0..4] != SIGNATURE {
            return Err(format!("Invalid or broken model file {path}!"));
        }

        let states = u64::from_le_bytes(bytes[4..12].try_into().unwrap()) as usize;
        let actions = u64::from_le_bytes(bytes[12..20].try_into().unwrap()) as usize;
        let epsilon = f32::from_le_bytes(bytes[20..24].try_into().unwrap());

        if self.states != states || self.actions != actions {
            return Err(format!(
                "Wrong State and Action size in file! Expected {}x{} - Found {}x{}!",
                self.states, self.actions, states, actions
            ));
        }

        let expected_len = states * actions * 4 + 24;
        if bytes.len() != expected_len {
            return Err(format!("Invalid or broken model file {path}!"));
        }

        self.table = bytes[24..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();

        self.epsilon = epsilon;
        self.eps_str = format!("{epsilon}");

        println!("Loaded trained model from {path}!");

        Ok(())
    }
}
