use macroquad::prelude::*;

#[macroquad::main("Snake Game")]
async fn main() {
    let mut last_update = get_time();
    let game_interval = 0.1;
    loop {
        //if is_key_pressed(KeyCode::W)
        if get_time() - last_update > game_interval {
            last_update = get_time();
        }
    }
}
