use crate::modules::environment::*;

pub fn print_vision(map: &Simulation) {
    let head_pos = map.snake.front().unwrap();
    let head_r = head_pos / map.col_size;
    let head_c = head_pos % map.col_size;
    println!("{}", "-".repeat(map.row_size));
    for r in 0..map.row_size {
        for c in 0..map.col_size {
            if head_r == r || head_c == c {
                match map.blocks[r * map.col_size + c] {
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
