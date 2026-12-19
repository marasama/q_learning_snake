use std::collections::VecDeque;

use rand::random_range;

pub enum ACTIONS {
    LEFT = 0,
    RIGHT = 1,
    UP = 2,
    DOWN = 3,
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
    g_app_pos: [usize; 3],
    r_app_pos: usize,
    row_size: usize,
    col_size: usize,
}

impl Map {
    fn fill_the_walls(map: &mut Vec<MapElements>, row_size: usize, col_size: usize) -> () {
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

        let g_app_pos = [
            Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple),
            Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple),
            Self::place_random(&mut blocks, row_size, col_size, MapElements::GreenApple),
        ];

        let r_app_pos = Self::place_random(&mut blocks, row_size, col_size, MapElements::RedApple);

        let snake = Self::place_snake(&mut blocks, row_size, col_size);

        Self {
            blocks,
            snake,
            g_app_pos,
            r_app_pos,
            row_size,
            col_size,
        }
    }
}
