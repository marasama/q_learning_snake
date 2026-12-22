use crate::modules::environment::*;

pub fn bot_step(map: &mut Simulation, learn: bool) -> bool {
    let state = convert_vision(map);
    let act = map.bot.choose_action(state, learn);
    let result = map.move_snake(act);

    let (reward, done) = match result {
        StepResult::Death => (map.bot.death_rew, true),
        StepResult::GreenApple => (map.bot.g_app_rew, false),
        StepResult::RedApple => (map.bot.r_app_rew, false),
        StepResult::Step => (map.bot.step_rew, false),
    };

    let next_state = if done { 0 } else { convert_vision(map) };

    if learn {
        map.bot.update(state, act, reward, next_state, done);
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
    let head_pos = map.snake.front().unwrap();
    let up = scan_direction(map, *head_pos, -(map.row_size as isize));
    let right = scan_direction(map, *head_pos, 1);
    let down = scan_direction(map, *head_pos, map.row_size as isize);
    let left = scan_direction(map, *head_pos, -1);

    (up as usize * 512) + (right as usize * 64) + (down as usize * 8) + (left as usize)
}
