use macroquad::prelude::*;
use q_learning_snake::modules::environment::*;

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
        map.draw();
        next_frame().await;
    }
}
