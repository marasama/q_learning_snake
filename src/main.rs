use macroquad::prelude::*;
use macroquad::ui::root_ui;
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

    let mut map = Map::new(width, height);
    print_vision(&map);
    loop {
        if is_key_pressed(KeyCode::R) {
            map = Map::new(width, height);
        }
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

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

        clear_background(BLACK);
        map.draw_map(0.33);
        map.draw_left_panel(0.33);
        next_frame().await;
    }
}
