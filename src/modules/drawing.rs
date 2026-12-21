use std::str::FromStr;

use crate::modules::environment::*;

use macroquad::{
    color::{DARKGREEN, DARKPURPLE},
    hash,
    math::RectOffset,
    prelude::{
        draw_rectangle, draw_rectangle_lines, draw_text, measure_text, screen_height, screen_width,
        vec2, Color, Vec2, BLACK, BLUE, DARKBLUE, DARKGRAY, GRAY, GREEN, PURPLE, RED, SKYBLUE,
        WHITE,
    },
    shapes::draw_line,
    ui::{
        root_ui,
        widgets::{self, Label},
        Skin,
    },
};

struct PanelLayout {
    panel_w: f32,
    margin: f32,
    unit: f32,
}

impl PanelLayout {
    fn new(panel_game_ratio: f32) -> Self {
        let (sw, sh) = (screen_width(), screen_height());
        Self {
            panel_w: sw * panel_game_ratio,
            margin: sw.min(sh) * 0.025,
            unit: sh / 12.,
        }
    }

    fn inner_w(&self) -> f32 {
        self.panel_w - 2.0 * self.margin
    }
}

impl Simulation {
    fn fit_font_size(text: &str, max_w: f32, max_h: f32) -> f32 {
        let w = measure_text(text, None, 100, 1.).width.max(1.0);
        (max_w / w * 100.).min(max_h).floor().max(1.0)
    }

    fn draw_text_centered(text: &str, cx: f32, cy: f32, size: f32, color: Color) {
        let d = measure_text(text, None, size as u16, 1.);
        draw_text(text, cx - d.width / 2.0, cy + d.height / 2.0, size, color);
    }

    fn number_input<K: FromStr + PartialEq + PartialOrd>(
        id: macroquad::ui::Id,
        label: &str,
        text: &mut String,
        pos: Vec2,
        size: Vec2,
        min: K,
        max: K,
    ) -> Option<K> {
        widgets::InputText::new(id)
            .size(size)
            .position(pos)
            .label(label)
            .ratio(0.5)
            .filter_numbers()
            .ui(&mut root_ui(), text);

        text.parse::<K>().ok().filter(|a| *a < max && *a > min)
    }
    pub fn draw_left_panel(&mut self, panel_game_ratio: f32) {
        let l = PanelLayout::new(panel_game_ratio);

        let button_style = root_ui()
            .style_builder()
            .font_size((l.unit * 0.5) as u16)
            .text_color(RED)
            .text_color_hovered(PURPLE)
            .color(Color::from_rgba(0, 0, 155, 255))
            .color_hovered(Color::from_rgba(155, 0, 155, 255))
            .margin(RectOffset::new(0., 0., 0., 0.))
            .build();
        let custom_skin = Skin {
            button_style,
            ..root_ui().default_skin()
        };
        root_ui().push_skin(&custom_skin);

        // Panel
        draw_rectangle(0.0, 0.0, l.panel_w, screen_height(), SKYBLUE);

        // Current Score - Record
        let score = format!("Score: {}", self.snake.len());
        let record = format!("Record: {}", self.record);
        let both = format!("{}   {}", score, record);
        let fs = Self::fit_font_size(&both, l.inner_w(), l.unit * 0.7);
        let rec_w = measure_text(&record, None, fs as u16, 1.0).width;
        draw_text(&score, l.margin, l.unit, fs, WHITE);
        draw_text(&record, l.panel_w - l.margin - rec_w, l.unit, fs, WHITE);

        // Reset Button
        if widgets::Button::new("Reset")
            .position(vec2(l.margin, l.unit * 2.))
            .size(vec2(l.inner_w(), l.unit))
            .ui(&mut root_ui())
        {
            self.reset_map();
            self.record = 3;
        }

        // Setting Label
        let thickness = (l.unit * 0.1).max(1.0);
        let (y1, y2) = (l.unit * 3.5, l.unit * 4.5);
        draw_line(l.margin, y1, l.panel_w - l.margin, y1, thickness, WHITE);
        draw_line(l.margin, y2, l.panel_w - l.margin, y2, thickness, WHITE);
        let text = "Training Settings";
        let fs = Self::fit_font_size(text, l.inner_w(), (y2 - y1) * 0.7);
        Self::draw_text_centered(text, l.panel_w / 2.0, (y1 + y2) / 2.0, fs, PURPLE);

        let wrong = "NOK";
        let correct = "OK";

        // Num of Sessions
        let text = "Number of Sessions";
        let fs = Self::fit_font_size(text, l.inner_w() / 1.5, l.unit * 0.5);
        Self::draw_text_centered(text, l.panel_w / 3.0, l.unit * 4.75, fs, DARKPURPLE);
        if let Some(v) = Self::number_input(
            hash!(),
            "",
            &mut self.ns_str,
            vec2(l.margin, l.unit * 5.),
            vec2(l.inner_w() / 1.5, l.unit * 0.3),
            1,
            10000,
        ) {
            self.num_sess = v;
            let fs = Self::fit_font_size(correct, l.inner_w(), l.unit * 0.6);
            Self::draw_text_centered(correct, 5.0 * l.panel_w / 6.0, l.unit * 5., fs, DARKGREEN);
        } else {
            let fs = Self::fit_font_size(wrong, l.inner_w(), l.unit * 0.6);
            Self::draw_text_centered(wrong, 5.0 * l.panel_w / 6.0, l.unit * 5., fs, RED);
        }
        draw_line(
            l.margin,
            l.unit * 5.5,
            l.panel_w - l.margin,
            l.unit * 5.5,
            thickness / 2.0,
            WHITE,
        );

        // Learning Rate
        let text = "Learning Rate";
        let fs = Self::fit_font_size(text, l.inner_w() / 3.0, l.unit * 0.5);
        Self::draw_text_centered(text, l.panel_w / 6.0, l.unit * 5.75, fs, DARKPURPLE);
        if let Some(v) = Self::number_input(
            hash!(),
            "",
            &mut self.bot.lr_str,
            vec2(l.margin, l.unit * 5.75),
            vec2(l.inner_w() / 3.0, l.unit * 0.3),
            0.0,
            1.0,
        ) {
            self.bot.learning_rate = v;
            let fs = Self::fit_font_size(correct, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(correct, 2.5 * l.panel_w / 6.0, l.unit * 6.20, fs, DARKGREEN);
        } else {
            let fs = Self::fit_font_size(wrong, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(wrong, 2.5 * l.panel_w / 6.0, l.unit * 6.20, fs, RED);
        }

        draw_line(
            l.panel_w / 2.0,
            l.unit * 5.5,
            l.panel_w / 2.0,
            l.unit * 6.5,
            thickness / 2.0,
            WHITE,
        );

        // Epsilon
        let text = "Epsilon";
        let fs = Self::fit_font_size(text, l.inner_w() / 3.0, l.unit * 0.5);
        Self::draw_text_centered(text, 2. * l.panel_w / 3.0, l.unit * 5.75, fs, DARKPURPLE);
        if let Some(v) = Self::number_input(
            hash!(),
            "",
            &mut self.bot.eps_str,
            vec2(l.panel_w / 2. + l.margin, l.unit * 5.46),
            vec2(l.inner_w() / 3.0, l.unit * 0.3),
            0.0,
            1.0,
        ) {
            self.bot.epsilon = v;
            let fs = Self::fit_font_size(correct, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(correct, 5.5 * l.panel_w / 6.0, l.unit * 6.20, fs, DARKGREEN);
        } else {
            let fs = Self::fit_font_size(wrong, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(wrong, 5.5 * l.panel_w / 6.0, l.unit * 6.20, fs, RED);
        }

        draw_line(
            l.margin,
            l.unit * 6.5,
            l.panel_w - l.margin,
            l.unit * 6.5,
            thickness / 2.0,
            WHITE,
        );

        // Minimum Epsilon
        let text = "Min. Epsilon";
        let fs = Self::fit_font_size(text, l.inner_w() / 3.0, l.unit * 0.5);
        Self::draw_text_centered(text, l.panel_w / 6.0, l.unit * 6.75, fs, DARKPURPLE);
        if let Some(v) = Self::number_input(
            hash!(),
            "",
            &mut self.bot.m_eps_str,
            vec2(l.margin, l.unit * 6.15),
            vec2(l.inner_w() / 3.0, l.unit * 0.3),
            0.0,
            1.0,
        ) {
            self.bot.min_epsilon = v;
            let fs = Self::fit_font_size(correct, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(correct, 2.5 * l.panel_w / 6.0, l.unit * 7.20, fs, DARKGREEN);
        } else {
            let fs = Self::fit_font_size(wrong, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(wrong, 2.5 * l.panel_w / 6.0, l.unit * 7.20, fs, RED);
        }

        draw_line(
            l.panel_w / 2.0,
            l.unit * 6.5,
            l.panel_w / 2.0,
            l.unit * 7.5,
            thickness / 2.0,
            WHITE,
        );

        // Epsilon Greed
        let text = "Epsilon Decay";
        let fs = Self::fit_font_size(text, l.inner_w() / 3.0, l.unit * 0.5);
        Self::draw_text_centered(text, 2. * l.panel_w / 3.0, l.unit * 6.75, fs, DARKPURPLE);
        if let Some(v) = Self::number_input(
            hash!(),
            "",
            &mut self.bot.eps_dec_str,
            vec2(l.panel_w / 2. + l.margin, l.unit * 5.89),
            vec2(l.inner_w() / 3.0, l.unit * 0.3),
            0.0,
            1.0,
        ) {
            self.bot.eps_decay = v;
            let fs = Self::fit_font_size(correct, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(correct, 5.5 * l.panel_w / 6.0, l.unit * 7.20, fs, DARKGREEN);
        } else {
            let fs = Self::fit_font_size(wrong, l.panel_w / 6.0, l.unit * 0.5);
            Self::draw_text_centered(wrong, 5.5 * l.panel_w / 6.0, l.unit * 7.20, fs, RED);
        }

        draw_line(
            l.margin,
            l.unit * 7.5,
            l.panel_w - l.margin,
            l.unit * 7.5,
            thickness / 2.0,
            WHITE,
        );

        if widgets::Button::new("Reset")
            .position(vec2(l.margin, l.unit * 2.))
            .size(vec2(l.inner_w(), l.unit))
            .ui(&mut root_ui())
        {
            self.reset_map();
            self.record = 3;
        }
        root_ui().pop_skin();
    }

    pub fn draw_map(&self, panel_game_ratio: f32) {
        let margin = 20.0;
        let w = self.row_size as f32;
        let h = self.col_size as f32;

        let panel_width = screen_width() * panel_game_ratio;
        // Subtracting borders + panel_width
        let avail_w = screen_width() - 2.0 * margin - panel_width;
        // Subtracting only borders
        let avail_h = screen_height() - 2.0 * margin;

        let cell = (avail_w / w).min(avail_h / h);
        let off_x = (screen_width() - cell * w) / 2.0 + panel_width / 2.0;
        let off_y = (margin + avail_h - cell * h) / 2.0;

        for (i, elem) in self.blocks.iter().enumerate() {
            let x = off_x + (i % self.row_size) as f32 * cell;
            let y = off_y + (i / self.row_size) as f32 * cell;

            let color: Color = match elem {
                MapElements::Head => DARKBLUE,
                MapElements::Tail => BLUE,
                MapElements::Wall => DARKGRAY,
                MapElements::Empty => GRAY,
                MapElements::RedApple => RED,
                MapElements::GreenApple => GREEN,
            };
            draw_rectangle(x, y, cell, cell, color);
            draw_rectangle_lines(x, y, cell, cell, 1.0, BLACK);
        }
    }
}
