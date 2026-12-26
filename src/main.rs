use macroquad::prelude::*;
use q_learning_snake::config::*;
use q_learning_snake::modules::agent::QTable;
use q_learning_snake::modules::environment::*;
use q_learning_snake::modules::interpreter::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Q-Learning Snake".to_owned(),
        window_width: 800,
        window_height: 600,
        ..Default::default()
    }
}

async fn run_visual(cfg: Config, bot: QTable) {
    let mut map = Simulation::new(cfg.width, cfg.height, bot.clone());
    print_vision(&map);
    if let Some(load) = cfg.load_path
        && let Err(e) = map.bot.load(&load)
    {
        eprintln!("{e}");
        std::process::exit(1);
    }
    let mut step_delay: f32 = 0.15;
    let mut timer: f32 = 0.0;
    loop {
        if map.session_count >= cfg.sessions {
            break;
        }

        if is_key_pressed(KeyCode::R) {
            map.reset_map();
        }
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Escape) {
            break;
        }

        if cfg.playable {
            let res = if is_key_pressed(KeyCode::W) {
                Some(map.move_snake(Actions::Up))
            } else if is_key_pressed(KeyCode::D) {
                Some(map.move_snake(Actions::Right))
            } else if is_key_pressed(KeyCode::S) {
                Some(map.move_snake(Actions::Down))
            } else if is_key_pressed(KeyCode::A) {
                Some(map.move_snake(Actions::Left))
            } else {
                None
            };
            if matches!(res, Some(StepResult::Death)) {
                map.reset_map();
            }
        } else if cfg.step_by_step {
            if is_key_pressed(KeyCode::Space) {
                let done = bot_step(&mut map, cfg.learn, true);
                if done && map.session_count.is_multiple_of(100) {
                    println!("Session {} / {}", map.session_count, cfg.sessions)
                }
            }
        } else {
            if is_key_pressed(KeyCode::Up) {
                step_delay = (step_delay * 0.7).max(0.1);
            }
            if is_key_pressed(KeyCode::Down) {
                step_delay = (step_delay * 1.4).min(2.0);
            }
            timer += get_frame_time();
            if timer >= step_delay {
                timer = 0.0;
                let done = bot_step(&mut map, cfg.learn, true);
                if done && map.session_count.is_multiple_of(100) {
                    println!("Session {} / {}", map.session_count, cfg.sessions)
                }
            }
        }
        clear_background(BLACK);
        map.draw_map(0.33);
        map.draw_left_panel(0.33);
        next_frame().await;
    }
    if let Some(save) = cfg.save_path
        && let Err(e) = map.bot.save(&save)
    {
        eprintln!("{e}");
        std::process::exit(1);
    }

    println!(
        "Game over, max length: {} - max duration: {}",
        map.record, map.max_duration
    );
}

fn run_headless(cfg: Config, bot: QTable) {
    let mut map = Simulation::new(cfg.width, cfg.height, bot.clone());
    if let Some(load) = cfg.load_path
        && let Err(e) = map.bot.load(&load)
    {
        eprintln!("{e}");
        std::process::exit(1);
    }
    loop {
        if map.session_count >= cfg.sessions {
            break;
        }
        let done = bot_step(&mut map, cfg.learn, false);
        if done && map.session_count.is_multiple_of(1000) {
            println!("Session {} / {}", map.session_count, cfg.sessions)
        }
    }

    if let Some(save) = cfg.save_path
        && let Err(e) = map.bot.save(&save)
    {
        eprintln!("{e}");
        std::process::exit(1);
    }

    println!(
        "Game over, max length: {} - max duration: {}",
        map.record, map.max_duration
    );
}

fn main() {
    let cfg = match Config::from_args() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    let bot = QTable::new(
        0.1,   // Learning Rate
        1.0,   // Epsilon
        0.01,  // Minimum Epsilon
        0.995, // Epsilon Decay
        0.9,   // Gamma
        2401,  // States
        4,     // Actions
        (15.0, -10.0, -100.0, -0.1), // Rewards ()
               // G_APP, R_APP, DEATH, STEP
    );
    if cfg.visual {
        macroquad::Window::from_config(window_conf(), run_visual(cfg, bot));
    } else {
        run_headless(cfg, bot);
    }
}
