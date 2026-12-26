use crate::modules::agent::*;
use std::collections::VecDeque;

use rand::random_range;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Actions {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

impl Actions {
    pub fn from_index(idx: usize) -> Actions {
        match idx {
            0 => Actions::Up,
            1 => Actions::Right,
            2 => Actions::Down,
            _ => Actions::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum MapElements {
    GreenApple,
    RedApple,
    Head,
    Tail,
    Wall,
    Empty,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StepResult {
    RedApple,
    GreenApple,
    Step,
    Death,
}

pub struct Simulation {
    pub blocks: Vec<MapElements>,
    pub snake: VecDeque<usize>,
    pub record: usize,
    pub row_size: usize,
    pub col_size: usize,
    pub num_sess: usize,
    pub ns_str: String,
    pub bot: QTable,
    pub session_count: usize,
    pub current_duration: usize,
    pub max_duration: usize,
    pub last_app_step: usize,
}

impl Simulation {
    pub fn reset_map(&mut self) {
        self.blocks = vec![MapElements::Empty; (self.row_size) * (self.col_size)];
        Self::fill_the_walls(&mut self.blocks, self.row_size, self.col_size);

        Self::place_random(
            &mut self.blocks,
            self.row_size,
            self.col_size,
            MapElements::GreenApple,
        );
        Self::place_random(
            &mut self.blocks,
            self.row_size,
            self.col_size,
            MapElements::GreenApple,
        );

        Self::place_random(
            &mut self.blocks,
            self.row_size,
            self.col_size,
            MapElements::RedApple,
        );

        self.last_app_step = 0;
        self.current_duration = 0;
        self.snake = Self::place_snake(&mut self.blocks, self.row_size, self.col_size);
    }
    pub fn move_snake(&mut self, action: Actions) -> StepResult {
        let head = *self.snake.front().unwrap();

        let mut res = StepResult::Step;
        let new_head = match action {
            Actions::Up => head - self.row_size,
            Actions::Right => head + 1,
            Actions::Down => head + self.row_size,
            Actions::Left => head - 1,
        };

        self.last_app_step += 1;
        self.current_duration += 1;

        let target = self.blocks[new_head];

        if target == MapElements::Wall || target == MapElements::Tail {
            return StepResult::Death;
        }
        if target == MapElements::RedApple && self.snake.len() <= 1 {
            return StepResult::Death;
        }
        if self.last_app_step >= (self.col_size * self.row_size) * 2 {
            return StepResult::Death;
        }

        if target == MapElements::GreenApple {
            self.last_app_step = 0;
            res = StepResult::GreenApple;
        } else {
            let tail = self.snake.pop_back().unwrap();
            self.blocks[tail] = MapElements::Empty;
        }

        if target == MapElements::RedApple {
            let tail = self.snake.pop_back().unwrap();
            res = StepResult::RedApple;
            self.blocks[tail] = MapElements::Empty;
        }

        if self.snake.front() == Some(&head) {
            self.blocks[head] = MapElements::Tail;
        } else {
            self.blocks[head] = MapElements::Empty;
        }

        self.snake.push_front(new_head);
        self.blocks[new_head] = MapElements::Head;

        if self.snake.len() >= (self.row_size - 2) * (self.col_size - 2) - 3 {
            return StepResult::GreenApple;
        }
        if target == MapElements::GreenApple || target == MapElements::RedApple {
            Self::place_random(&mut self.blocks, self.row_size, self.col_size, target);
        }
        if self.snake.len() > self.record {
            self.record = self.snake.len();
        }

        if self.current_duration > self.max_duration {
            self.max_duration = self.current_duration;
        }
        res
    }

    fn fill_the_walls(map: &mut [MapElements], row_size: usize, col_size: usize) {
        if row_size == 0 || col_size == 0 {
            return;
        }

        for (i, cell) in map.iter_mut().enumerate() {
            let row = i / row_size;
            let col = i % row_size;

            if row == 0 || row == col_size - 1 || col == 0 || col == row_size - 1 {
                *cell = MapElements::Wall;
            }
        }
    }

    fn place_random(
        map: &mut [MapElements],
        row_size: usize,
        col_size: usize,
        elem: MapElements,
    ) -> usize {
        loop {
            let row = random_range(1..col_size - 1);
            let col = random_range(1..row_size - 1);

            let pos = row * row_size + col;
            if map[pos] == MapElements::Empty {
                map[pos] = elem;
                return pos;
            }
        }
    }

    fn check_empty(map: &[MapElements], pos: usize) -> bool {
        map[pos] == MapElements::Empty
    }

    fn place_snake(map: &mut [MapElements], row_size: usize, col_size: usize) -> VecDeque<usize> {
        // [0-Up, 1-Right, 2-Down, 3-Left]
        let offsets: [isize; 4] = [-(row_size as isize), 1, (row_size as isize), -1];
        loop {
            let mut snake = VecDeque::new();

            snake.push_front(Self::place_random(
                map,
                row_size,
                col_size,
                MapElements::Head,
            ));
            while snake.len() < 3 {
                let last = snake.back().unwrap();
                let free: Vec<usize> = offsets
                    .iter()
                    .map(|o| (*last as isize + o) as usize)
                    .filter(|p| Self::check_empty(map, *p))
                    .collect();

                if free.is_empty() {
                    break;
                }

                let next = free[random_range(0..free.len())];
                map[next] = MapElements::Tail;
                snake.push_back(next);
            }

            if snake.len() == 3 {
                return snake;
            }

            for &p in &snake {
                map[p] = MapElements::Empty;
            }
        }
    }

    pub fn new(row_size: usize, col_size: usize, bot: QTable) -> Self {
        assert!(row_size * col_size >= 9, "Map size is to small!");
        let row_size = row_size + 2;
        let col_size = col_size + 2;
        let mut blocks = vec![MapElements::Empty; (row_size) * (col_size)];
        Self::fill_the_walls(&mut blocks, row_size, col_size);

        Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple);
        Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple);

        Self::place_random(&mut blocks, row_size, col_size, MapElements::RedApple);

        let snake = Self::place_snake(&mut blocks, row_size, col_size);

        Self {
            last_app_step: 0,
            blocks,
            snake,
            record: 3,
            num_sess: 10,
            ns_str: String::from("10"),
            row_size,
            col_size,
            bot,
            session_count: 0,
            current_duration: 0,
            max_duration: 0,
        }
    }
}
