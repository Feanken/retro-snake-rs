use macroquad::prelude::*;
use snake_core::{Direction, GameConfig, GameStatus, RetroTheme, SnakeGame, ThemeId, TickEvent};

fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

fn rgba(c: [u8; 3], a: u8) -> Color {
    Color::from_rgba(c[0], c[1], c[2], a)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Retro Snake 2000s".to_owned(),
        window_width: 520,
        window_height: 760,
        window_resizable: true,
        ..Default::default()
    }
}

struct ButtonRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl ButtonRect {
    fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

fn draw_button(rect: &ButtonRect, label: &str, bg: Color, border: Color, fg: Color) -> bool {
    let (mx, my) = mouse_position();
    let hovered = rect.contains(mx, my);
    let fill = if hovered {
        Color::new(
            (bg.r + 0.08).min(1.0),
            (bg.g + 0.08).min(1.0),
            (bg.b + 0.08).min(1.0),
            1.0,
        )
    } else {
        bg
    };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);

    let font_size = (rect.h * 0.42).clamp(13.0, 20.0);
    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - dims.width) * 0.5,
        rect.y + (rect.h + dims.height) * 0.5 - 2.0,
        font_size,
        fg,
    );

    hovered && is_mouse_button_pressed(MouseButton::Left)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = SnakeGame::new(GameConfig::default());
    let mut theme_id = ThemeId::NokiaLcd;
    let mut accumulator = 0.0f32;
    let mut flash_timer = 0.0f32;
    let mut swipe_start: Option<(f32, f32)> = None;

    loop {
        let dt = get_frame_time().min(0.1);
        let theme = RetroTheme::from_id(theme_id);

        if flash_timer > 0.0 {
            flash_timer = (flash_timer - dt).max(0.0);
        }

        // Keyboard input
        if is_key_pressed(KeyCode::T) {
            theme_id = theme_id.next();
        }
        if is_key_pressed(KeyCode::M) {
            let next_mode = game.config.mode.toggle();
            game.set_mode(next_mode);
        }
        if is_key_pressed(KeyCode::L) {
            let next_maze = game.config.maze.next();
            game.set_maze(next_maze);
        }
        if is_key_pressed(KeyCode::Key1) {
            game.set_speed_level(1);
        } else if is_key_pressed(KeyCode::Key2) {
            game.set_speed_level(2);
        } else if is_key_pressed(KeyCode::Key3) {
            game.set_speed_level(3);
        } else if is_key_pressed(KeyCode::Key4) {
            game.set_speed_level(4);
        } else if is_key_pressed(KeyCode::Key5) {
            game.set_speed_level(5);
        }

        if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
            game.toggle_pause();
        }
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            match game.status {
                GameStatus::Menu | GameStatus::GameOver => {
                    game.start();
                    accumulator = 0.0;
                }
                GameStatus::Paused => game.toggle_pause(),
                GameStatus::Playing => {}
            }
        }

        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            game.queue_direction(Direction::Up);
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            game.queue_direction(Direction::Down);
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            game.queue_direction(Direction::Left);
        } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            game.queue_direction(Direction::Right);
        }

        // Fixed-timestep simulation
        if game.status == GameStatus::Playing {
            accumulator += dt;
            let interval = game.tick_interval_secs();
            while accumulator >= interval {
                accumulator -= interval;
                let ev = game.tick();
                if matches!(ev, TickEvent::AteFood | TickEvent::AteBonusFood) {
                    flash_timer = 0.12;
                }
                if game.status != GameStatus::Playing {
                    break;
                }
            }
        }

        // Layout calculation
        let sw = screen_width();
        let sh = screen_height();
        clear_background(rgb(theme.shell_bg));

        let shell_w = (sw - 24.0).clamp(300.0, 500.0);
        let shell_h = (sh - 24.0).clamp(480.0, 760.0);
        let shell_x = (sw - shell_w) * 0.5;
        let shell_y = (sh - shell_h) * 0.5;

        // Handheld shell & speaker grille
        draw_rectangle(shell_x, shell_y, shell_w, shell_h, rgb(theme.bezel_bg));
        draw_rectangle_lines(
            shell_x,
            shell_y,
            shell_w,
            shell_h,
            3.0,
            rgba(theme.accent, 140),
        );

        let grille_y = shell_y + 18.0;
        for i in -3..=3 {
            draw_circle(
                shell_x + shell_w * 0.5 + i as f32 * 10.0,
                grille_y,
                2.2,
                rgba(theme.text_muted, 150),
            );
        }

        // LCD Screen area
        let pad = 20.0;
        let lcd_x = shell_x + pad;
        let lcd_y = shell_y + 36.0;
        let lcd_w = shell_w - pad * 2.0;
        let hud_h = 34.0;
        let keypad_h = 205.0;
        let lcd_h = (shell_h - 36.0 - keypad_h - 24.0).max(200.0);

        draw_rectangle(
            lcd_x - 4.0,
            lcd_y - 4.0,
            lcd_w + 8.0,
            lcd_h + 8.0,
            rgb(theme.shell_bg),
        );
        draw_rectangle(lcd_x, lcd_y, lcd_w, lcd_h, rgb(theme.screen_bg));

        // HUD bar inside LCD
        draw_line(
            lcd_x + 6.0,
            lcd_y + hud_h,
            lcd_x + lcd_w - 6.0,
            lcd_y + hud_h,
            1.5,
            rgba(theme.text_muted, 180),
        );
        let hud_text = format!(
            "SCR:{:04}  HI:{:04}  {}  S{}",
            game.score,
            game.high_score,
            game.config.mode.label().to_uppercase(),
            game.config.speed_level
        );
        draw_text(
            &hud_text,
            lcd_x + 10.0,
            lcd_y + 22.0,
            17.0,
            rgb(theme.text_primary),
        );

        // Playfield grid inside LCD
        let board_area_x = lcd_x + 8.0;
        let board_area_y = lcd_y + hud_h + 8.0;
        let board_area_w = lcd_w - 16.0;
        let board_area_h = lcd_h - hud_h - 16.0;

        let cell_size = (board_area_w / game.config.width as f32)
            .min(board_area_h / game.config.height as f32)
            .floor()
            .max(6.0);
        let grid_w = cell_size * game.config.width as f32;
        let grid_h = cell_size * game.config.height as f32;
        let gx = board_area_x + (board_area_w - grid_w) * 0.5;
        let gy = board_area_y + (board_area_h - grid_h) * 0.5;

        // Grid border & subtle pixel matrix
        let border_col = if flash_timer > 0.0 {
            rgb(theme.accent)
        } else {
            rgb(theme.text_primary)
        };
        draw_rectangle_lines(
            gx - 2.0,
            gy - 2.0,
            grid_w + 4.0,
            grid_h + 4.0,
            2.0,
            border_col,
        );

        for x in 0..=game.config.width {
            let px = gx + x as f32 * cell_size;
            draw_line(px, gy, px, gy + grid_h, 1.0, rgba(theme.grid_line, 110));
        }
        for y in 0..=game.config.height {
            let py = gy + y as f32 * cell_size;
            draw_line(gx, py, gx + grid_w, py, 1.0, rgba(theme.grid_line, 110));
        }

        // Draw Maze Obstacles
        for obs in &game.obstacles {
            let ox = gx + obs.x as f32 * cell_size;
            let oy = gy + obs.y as f32 * cell_size;
            draw_rectangle(
                ox + 1.0,
                oy + 1.0,
                (cell_size - 2.0).max(3.0),
                (cell_size - 2.0).max(3.0),
                rgba(theme.text_primary, 210),
            );
            draw_rectangle_lines(
                ox + 2.0,
                oy + 2.0,
                (cell_size - 4.0).max(2.0),
                (cell_size - 4.0).max(2.0),
                1.0,
                rgb(theme.screen_bg),
            );
        }

        // Draw Food
        let pulse = ((get_time() * 6.0).sin() * 0.12 + 0.88) as f32;
        let fx = gx + game.food.x as f32 * cell_size;
        let fy = gy + game.food.y as f32 * cell_size;
        let f_pad = cell_size * (1.0 - pulse) * 0.5 + 2.0;
        draw_rectangle(
            fx + f_pad,
            fy + f_pad,
            (cell_size - f_pad * 2.0).max(3.0),
            (cell_size - f_pad * 2.0).max(3.0),
            rgb(theme.food),
        );

        // Draw Bonus Food & countdown bar
        if let Some(bonus) = game.bonus_food {
            let bx = gx + bonus.pos.x as f32 * cell_size + cell_size * 0.5;
            let by = gy + bonus.pos.y as f32 * cell_size + cell_size * 0.5;
            draw_circle(bx, by, cell_size * 0.38, rgb(theme.bonus_food));

            let ratio = (bonus.ticks_remaining as f32 / 32.0).clamp(0.0, 1.0);
            draw_rectangle(gx, gy - 6.0, grid_w * ratio, 3.0, rgb(theme.bonus_food));
        }

        // Draw Snake
        for (idx, seg) in game.snake.iter().enumerate() {
            let sx = gx + seg.x as f32 * cell_size;
            let sy = gy + seg.y as f32 * cell_size;
            let inset = if idx == 0 { 1.0 } else { 2.0 };
            let col = if idx == 0 {
                rgb(theme.snake_head)
            } else {
                rgb(theme.snake_body)
            };
            draw_rectangle(
                sx + inset,
                sy + inset,
                (cell_size - inset * 2.0).max(3.0),
                (cell_size - inset * 2.0).max(3.0),
                col,
            );

            if idx == 0 && cell_size >= 8.0 {
                let eye_r = (cell_size * 0.11).max(1.5);
                let (e1, e2) = match game.direction {
                    Direction::Up => (
                        (sx + cell_size * 0.30, sy + cell_size * 0.28),
                        (sx + cell_size * 0.70, sy + cell_size * 0.28),
                    ),
                    Direction::Down => (
                        (sx + cell_size * 0.30, sy + cell_size * 0.72),
                        (sx + cell_size * 0.70, sy + cell_size * 0.72),
                    ),
                    Direction::Left => (
                        (sx + cell_size * 0.28, sy + cell_size * 0.30),
                        (sx + cell_size * 0.28, sy + cell_size * 0.70),
                    ),
                    Direction::Right => (
                        (sx + cell_size * 0.72, sy + cell_size * 0.30),
                        (sx + cell_size * 0.72, sy + cell_size * 0.70),
                    ),
                };
                draw_circle(e1.0, e1.1, eye_r, rgb(theme.screen_bg));
                draw_circle(e2.0, e2.1, eye_r, rgb(theme.screen_bg));
            }
        }

        // Overlays (Menu / Paused / Game Over)
        if game.status != GameStatus::Playing {
            draw_rectangle(gx, gy, grid_w, grid_h, rgba(theme.screen_bg, 215));
            let (title, sub1, sub2) = match game.status {
                GameStatus::Menu => (
                    "SNAKE 2000s",
                    "Press SPACE / ENTER or START",
                    "[M] Mode  [1-5] Speed  [T] Theme",
                ),
                GameStatus::Paused => {
                    ("PAUSED", "Press P / SPACE to Resume", "[M] Mode  [T] Theme")
                }
                GameStatus::GameOver => (
                    "GAME OVER",
                    "Press SPACE / ENTER or START",
                    "Try again for a new High Score!",
                ),
                GameStatus::Playing => ("", "", ""),
            };

            let t_dim = measure_text(title, None, 28, 1.0);
            draw_text(
                title,
                gx + (grid_w - t_dim.width) * 0.5,
                gy + grid_h * 0.40,
                28.0,
                rgb(theme.text_primary),
            );
            let s1_dim = measure_text(sub1, None, 16, 1.0);
            draw_text(
                sub1,
                gx + (grid_w - s1_dim.width) * 0.5,
                gy + grid_h * 0.54,
                16.0,
                rgb(theme.text_primary),
            );
            let s2_dim = measure_text(sub2, None, 14, 1.0);
            draw_text(
                sub2,
                gx + (grid_w - s2_dim.width) * 0.5,
                gy + grid_h * 0.65,
                14.0,
                rgb(theme.text_muted),
            );
        }

        // Handheld Keypad (D-Pad + Action Buttons)
        let kp_y = lcd_y + lcd_h + 16.0;
        let btn_bg = rgb(theme.shell_bg);
        let btn_border = rgba(theme.accent, 180);
        let btn_fg = rgb(theme.accent);

        // D-Pad on the left
        let dpad_cx = shell_x + shell_w * 0.28;
        let dpad_cy = kp_y + 90.0;
        let d_size = 44.0;
        let up_btn = ButtonRect {
            x: dpad_cx - d_size * 0.5,
            y: dpad_cy - d_size * 1.5 - 4.0,
            w: d_size,
            h: d_size,
        };
        let down_btn = ButtonRect {
            x: dpad_cx - d_size * 0.5,
            y: dpad_cy + d_size * 0.5 + 4.0,
            w: d_size,
            h: d_size,
        };
        let left_btn = ButtonRect {
            x: dpad_cx - d_size * 1.5 - 4.0,
            y: dpad_cy - d_size * 0.5,
            w: d_size,
            h: d_size,
        };
        let right_btn = ButtonRect {
            x: dpad_cx + d_size * 0.5 + 4.0,
            y: dpad_cy - d_size * 0.5,
            w: d_size,
            h: d_size,
        };

        if draw_button(&up_btn, "^", btn_bg, btn_border, btn_fg) {
            game.queue_direction(Direction::Up);
        }
        if draw_button(&down_btn, "v", btn_bg, btn_border, btn_fg) {
            game.queue_direction(Direction::Down);
        }
        if draw_button(&left_btn, "<", btn_bg, btn_border, btn_fg) {
            game.queue_direction(Direction::Left);
        }
        if draw_button(&right_btn, ">", btn_bg, btn_border, btn_fg) {
            game.queue_direction(Direction::Right);
        }

        // Action buttons on the right
        let act_x = shell_x + shell_w * 0.56;
        let act_w = shell_w * 0.36;
        let half_w = (act_w - 6.0) * 0.5;
        let start_btn = ButtonRect {
            x: act_x,
            y: kp_y + 8.0,
            w: act_w,
            h: 34.0,
        };
        let pause_btn = ButtonRect {
            x: act_x,
            y: kp_y + 48.0,
            w: half_w,
            h: 32.0,
        };
        let spd_btn = ButtonRect {
            x: act_x + half_w + 6.0,
            y: kp_y + 48.0,
            w: half_w,
            h: 32.0,
        };
        let mode_btn = ButtonRect {
            x: act_x,
            y: kp_y + 86.0,
            w: act_w,
            h: 32.0,
        };
        let maze_btn = ButtonRect {
            x: act_x,
            y: kp_y + 124.0,
            w: act_w,
            h: 32.0,
        };
        let theme_btn = ButtonRect {
            x: act_x,
            y: kp_y + 162.0,
            w: act_w,
            h: 32.0,
        };

        let start_label = match game.status {
            GameStatus::Playing => "RESTART",
            GameStatus::Paused => "RESUME",
            _ => "START",
        };
        if draw_button(&start_btn, start_label, btn_bg, btn_border, btn_fg) {
            if game.status == GameStatus::Paused {
                game.toggle_pause();
            } else {
                game.start();
                accumulator = 0.0;
            }
        }
        if draw_button(&pause_btn, "PAUSE", btn_bg, btn_border, btn_fg) {
            game.toggle_pause();
        }
        if draw_button(
            &spd_btn,
            &format!("SPD:{}", game.config.speed_level),
            btn_bg,
            btn_border,
            btn_fg,
        ) {
            let next_spd = if game.config.speed_level >= 5 {
                1
            } else {
                game.config.speed_level + 1
            };
            game.set_speed_level(next_spd);
        }
        if draw_button(
            &mode_btn,
            &format!("MODE: {}", game.config.mode.label().to_uppercase()),
            btn_bg,
            btn_border,
            btn_fg,
        ) {
            let next_mode = game.config.mode.toggle();
            game.set_mode(next_mode);
        }
        if draw_button(
            &maze_btn,
            &format!("MAZE: {}", game.config.maze.label().to_uppercase()),
            btn_bg,
            btn_border,
            btn_fg,
        ) {
            let next_maze = game.config.maze.next();
            game.set_maze(next_maze);
        }
        if draw_button(&theme_btn, theme.id.name(), btn_bg, btn_border, btn_fg) {
            theme_id = theme_id.next();
        }

        // Swipe gesture on LCD screen (touch or mouse drag)
        let lcd_rect = ButtonRect {
            x: lcd_x,
            y: lcd_y,
            w: lcd_w,
            h: lcd_h,
        };
        let (mx, my) = mouse_position();
        if is_mouse_button_pressed(MouseButton::Left) && lcd_rect.contains(mx, my) {
            swipe_start = Some((mx, my));
        }
        if let Some((sx0, sy0)) = swipe_start {
            if is_mouse_button_down(MouseButton::Left) {
                let dx = mx - sx0;
                let dy = my - sy0;
                let threshold = 24.0;
                if dx.abs() > threshold || dy.abs() > threshold {
                    if dx.abs() > dy.abs() {
                        if dx > 0.0 {
                            game.queue_direction(Direction::Right);
                        } else {
                            game.queue_direction(Direction::Left);
                        }
                    } else if dy > 0.0 {
                        game.queue_direction(Direction::Down);
                    } else {
                        game.queue_direction(Direction::Up);
                    }
                    swipe_start = Some((mx, my));
                }
            } else {
                swipe_start = None;
            }
        }

        next_frame().await;
    }
}
