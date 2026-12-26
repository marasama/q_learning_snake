use crate::modules::environment::*;

pub fn bot_step(map: &mut Simulation, learn: bool, verbose: bool) -> bool {
    let dirs = get_visions_dir(map);
    let state = encode_dirs(dirs);
    let act = map.bot.choose_action(state, learn);

    if verbose {
        print_vision(map);
        println!("{:?}\n", act);
    }

    let result = map.move_snake(act);

    let (reward, done) = match result {
        StepResult::Death => (map.bot.death_rew, true),
        StepResult::GreenApple => (map.bot.g_app_rew, false),
        StepResult::RedApple => (map.bot.r_app_rew, false),
        StepResult::Step => (map.bot.step_rew, false),
    };

    let next_dirs = if done { [0; 4] } else { get_visions_dir(map) };

    if learn {
        for sym in SYMMETRIES {
            let s_sym = encode_dirs(transforms_dir(dirs, sym));
            let a_sym = Actions::from_index(sym[act as usize]);
            let ns_sym = if done {
                0
            } else {
                encode_dirs(transforms_dir(next_dirs, sym))
            };

            map.bot.update(s_sym, a_sym, reward, ns_sym, done);
        }
    }

    if done {
        if learn {
            map.bot.decay_epsilon();
        }
        map.session_count += 1;
        map.reset_map();
    }
    done
}

pub fn print_vision(map: &Simulation) {
    let head_pos = map.snake.front().unwrap();
    let head_r = head_pos / map.row_size;
    let head_c = head_pos % map.row_size;
    println!("{}", "-".repeat(map.row_size));
    for r in 0..map.col_size {
        for c in 0..map.row_size {
            if head_r == r || head_c == c {
                match map.blocks[r * map.row_size + c] {
                    MapElements::Wall => print!("W"),
                    MapElements::Head => print!("H"),
                    MapElements::Tail => print!("S"),
                    MapElements::GreenApple => print!("G"),
                    MapElements::RedApple => print!("R"),
                    MapElements::Empty => print!("0"),
                }
            } else {
                print!(" ")
            };
        }
        println!();
    }
    println!("{}", "-".repeat(map.row_size));
    println!();
}

#[derive(Clone, Copy, PartialEq)]
pub enum States {
    LargeEmpty = 0,
    MediumEmpty = 1, // Two block emptiness
    SmallEmpty = 2,  // One block emptiness
    Death = 3,       // There is death beyond
    FarGreApp = 4,   // There is green apple but far
    GreApp = 5,      // There is green apple nearby
    RedApp = 6,      // There is green apple nearby
}

pub fn scan_direction(map: &Simulation, head: usize, inc: isize) -> States {
    let mut idx = (head as isize + inc) as usize;
    match map.blocks[idx] {
        MapElements::Wall | MapElements::Tail | MapElements::Head => States::Death,
        MapElements::RedApple => States::RedApp,
        MapElements::GreenApple => States::GreApp,
        MapElements::Empty => {
            let mut i = 0;
            while map.blocks[idx] != MapElements::Wall {
                idx = (idx as isize + inc) as usize;
                if map.blocks[idx] == MapElements::GreenApple {
                    return States::FarGreApp;
                }
                if map.blocks[idx] == MapElements::Tail
                    || map.blocks[idx] == MapElements::Wall
                    || map.blocks[idx] == MapElements::RedApple
                {
                    if i == 0 {
                        return States::SmallEmpty;
                    } else if i == 1 || i == 2 {
                        return States::MediumEmpty;
                    } else {
                        return States::LargeEmpty;
                    }
                }
                i += 1;
            }

            if i == 0 {
                States::SmallEmpty
            } else if i == 1 || i == 2 {
                States::MediumEmpty
            } else {
                States::LargeEmpty
            }
        }
    }
}

pub fn convert_vision(map: &Simulation) -> usize {
    encode_dirs(get_visions_dir(map))
}

const NUM_STATES: usize = 7;

const SYMMETRIES: [[usize; 4]; 8] = [
    [0, 1, 2, 3], // Original
    [1, 2, 3, 0], // 90 Degree
    [2, 3, 0, 1], // 180 Degree
    [3, 0, 1, 2], // 270 Degree
    [0, 3, 2, 1], // Vertical Mirror
    [1, 0, 3, 2], // Vertical Mirror + 90 Degree
    [2, 1, 0, 3], // Vertical Mirror + 180 Degree
    [3, 2, 1, 0], // Vertical Miror + 270 Degree
];

pub fn get_visions_dir(map: &Simulation) -> [usize; 4] {
    let head = map.snake.front().unwrap();
    [
        scan_direction(map, *head, -(map.row_size as isize)) as usize,
        scan_direction(map, *head, 1) as usize,
        scan_direction(map, *head, map.row_size as isize) as usize,
        scan_direction(map, *head, -1) as usize,
    ]
}

pub fn transforms_dir(dirs: [usize; 4], sym: [usize; 4]) -> [usize; 4] {
    let mut new_dirs = [0; 4];
    for old_dir in 0..4 {
        new_dirs[sym[old_dir]] = dirs[old_dir];
    }
    new_dirs
}

pub fn encode_dirs(dirs: [usize; 4]) -> usize {
    dirs[0] * 343 + dirs[1] * 49 + dirs[2] * 7 + dirs[3]
}
