use macroquad::prelude::*;
use q_learning_snake::modules::agent::QTable;
use q_learning_snake::modules::environment::*;
use q_learning_snake::modules::interpreter::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake game".to_owned(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let height = 10;
    let width = 10;

    let is_user_active = true;

    let bot = QTable::new(
        0.1,
        1.0,
        0.01,
        0.995,
        0.9,
        2401,
        4,
        (15.0, -10.0, -100.0, -0.1),
    );
    let mut map = Simulation::new(width, height, bot.clone());
    while map.session_count < 1_000_000 {
        bot_step(&mut map, true);
    }
    //map.record = 0;
    print_vision(&map);
    loop {
        if is_key_pressed(KeyCode::R) {
            map = Simulation::new(width, height, bot.clone());
        }
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_user_active {
            if is_key_pressed(KeyCode::W) {
                map.move_snake(Actions::Up);
            }
            if is_key_pressed(KeyCode::D) {
                map.move_snake(Actions::Right);
            }
            if is_key_pressed(KeyCode::S) {
                map.move_snake(Actions::Down);
            }
            if is_key_pressed(KeyCode::A) {
                map.move_snake(Actions::Left);
            }
        }
        bot_step(&mut map, false);
        clear_background(BLACK);
        map.draw_map(0.33);
        map.draw_left_panel(0.33);
        next_frame().await;
    }
}
