use std::env::args;
use std::result::Result;
pub struct Config {
    pub sessions: usize,
    pub save_path: Option<String>,
    pub load_path: Option<String>,
    pub visual: bool,
    pub learn: bool,
    pub step_by_step: bool,
    pub width: usize,
    pub height: usize,
    pub playable: bool,
}

impl Config {
    pub fn from_args() -> Result<Self, String> {
        let mut cfg = Self {
            sessions: 10,
            save_path: None,
            load_path: None,
            visual: true,
            learn: true,
            step_by_step: false,
            width: 10,
            height: 10,
            playable: false,
        };

        let mut args = std::env::args().skip(1);

        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-sessions" | "--sessions" => {
                    let val = args.next().ok_or("Session must take a usize as value!")?;
                    cfg.sessions = val
                        .parse()
                        .map_err(|_| format!("Unvalid session number: {val}!"))?;

                    if cfg.sessions == 0 {
                        return Err("Session number must be larger than 0!".into());
                    }
                }

                "-save" | "--save" => {
                    cfg.save_path = Some(args.next().ok_or("\"save\" expects a path value!")?);
                }

                "-load" | "--load" => {
                    cfg.load_path = Some(args.next().ok_or("\"load\" expects a path value!")?);
                }

                "-visual" | "--visual" => {
                    let val = args
                        .next()
                        .ok_or("\"visual\" expects \"on\" or \"off\" value!")?;

                    match val.as_str() {
                        "on" => cfg.visual = true,
                        "off" => cfg.visual = false,
                        _ => return Err("\"visual\" expects \"on\" or \"off\" value!".into()),
                    }
                }

                "-dontlearn" | "--dontlearn" => cfg.learn = false,

                "-step-by-step" | "--step-by-step" => cfg.step_by_step = true,

                "-height" | "--height" => {
                    let val = args
                        .next()
                        .ok_or("\"height\" expects a usize value! (Default: 10)")?;

                    cfg.height = val
                        .parse()
                        .map_err(|_| format!("Unvalid height number: {val}!"))?;

                    if cfg.height < 5 {
                        return Err("Height must be bigger than 5!".into());
                    }
                }
                "-width" | "--width" => {
                    let val = args
                        .next()
                        .ok_or("\"width\" expects a usize value! (Default: 10)")?;

                    cfg.width = val
                        .parse()
                        .map_err(|_| format!("Unvalid width number: {val}!"))?;

                    if cfg.width < 5 {
                        return Err("width must be bigger than 5!".into());
                    }
                }
                "-playable" | "--playable" => {
                    let val = args
                        .next()
                        .ok_or("\"playable\" expects \"on\" or \"off\" value!")?;

                    match val.as_str() {
                        "on" => cfg.playable = true,
                        "off" => cfg.playable = false,
                        _ => return Err("\"playable\" expects \"on\" or \"off\" value!".into()),
                    }
                }

                "-h" | "--help" => {
                    return Err("Usage: q_learning_snake [-sessions N] [-save PATH] [-load PATH] [-visual on|off] [-dontlearn] [-step-by-step] [-width N] [-height N]".into());
                }
                other => return Err(format!("Undefined argument {other}")),
            }
        }
        Ok(cfg)
    }
}
