use std::collections::VecDeque;

use rand::{distr::slice::Empty, random_range};

use macroquad::prelude::{
    draw_rectangle, draw_rectangle_lines, draw_text, screen_height, screen_width, Color, BLACK,
    BLUE, DARKBLUE, DARKGRAY, GRAY, GREEN, RED, WHITE,
};

pub enum Actions {
    Up,
    Right,
    Down,
    Left,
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

pub struct Map {
    blocks: Vec<MapElements>,
    snake: VecDeque<usize>,
    row_size: usize,
    col_size: usize,
}

impl Map {
    fn reset_map(&mut self) {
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
            MapElements::GreenApple,
        );

        Self::place_random(
            &mut self.blocks,
            self.row_size,
            self.col_size,
            MapElements::RedApple,
        );

        self.snake = Self::place_snake(&mut self.blocks, self.row_size, self.col_size);
    }
    pub fn move_snake(&mut self, action: Actions) -> bool {
        let head = *self.snake.front().unwrap();

        let mut res = true;
        let new_head = match action {
            Actions::Up => head - self.row_size,
            Actions::Right => head + 1,
            Actions::Down => head + self.row_size,
            Actions::Left => head - 1,
        };

        let target = self.blocks[new_head];

        if target == MapElements::Wall {
            res = false;
        }

        if target != MapElements::GreenApple {
            let tail = self.snake.pop_back().unwrap();
            self.blocks[tail] = MapElements::Empty;
        }

        if target == MapElements::RedApple {
            if let Some(tail) = self.snake.pop_back() {
                self.blocks[tail] = MapElements::Empty;
            } else {
                res = false;
            }
        }

        if self.blocks[new_head] == MapElements::Tail {
            res = false;
        }

        if self.snake.front() == Some(&head) {
            self.blocks[head] = MapElements::Tail;
        } else {
            self.blocks[head] = MapElements::Empty;
        }

        self.snake.push_front(new_head);
        self.blocks[new_head] = MapElements::Head;

        if target == MapElements::GreenApple || target == MapElements::RedApple {
            Self::place_random(&mut self.blocks, self.row_size, self.col_size, target);
        }
        if !res {
            self.reset_map();
            return false;
        }
        true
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
            let row = random_range(0..col_size - 1);
            let col = random_range(0..row_size - 1);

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

    pub fn new(row_size: usize, col_size: usize) -> Self {
        assert!(row_size * col_size >= 9, "Map size is to small!");
        let row_size = row_size + 2;
        let col_size = col_size + 2;
        let mut blocks = vec![MapElements::Empty; (row_size) * (col_size)];
        Self::fill_the_walls(&mut blocks, row_size, col_size);

        Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple);
        Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple);
        Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple);

        Self::place_random(&mut blocks, row_size, col_size, MapElements::RedApple);

        let snake = Self::place_snake(&mut blocks, row_size, col_size);

        Self {
            blocks,
            snake,
            row_size,
            col_size,
        }
    }

    pub fn draw(&self) {
        let score_height = 50.;
        let margin = 20.0;
        let w = self.row_size as f32;
        let h = self.col_size as f32;

        let avail_w = screen_width() - 2.0 * margin;
        let avail_h = screen_height() - 2.0 * margin;

        let cell = (avail_w / w).min(avail_h / h);
        let off_x = (screen_width() - cell * w) / 2.0;
        let off_y = margin + score_height + (avail_h - cell * h) / 2.0;

        for (i, elem) in self.blocks.iter().enumerate() {
            let x = off_x + (i % self.row_size) as f32 * cell;
            let y = off_y + (i / self.row_size) as f32 * cell;

            let color: Color = match elem {
                MapElements::Head => DARKBLUE,
                MapElements::Tail => BLUE,
                MapElements::Wall => DARKGRAY,
                MapElements::Empty => GRAY,
                MapElements::RedApple => RED,
                MapElements::GreenApple => GREEN,
            };
            draw_rectangle(x, y, cell, cell, color);
            draw_rectangle_lines(x, y, cell, cell, 1.0, BLACK);
        }
        let text = format!("Score: {}", self.snake.len());
        draw_text(text, avail_w / 2. - 40.0, 40.0, 36.0, WHITE);
    }
}
