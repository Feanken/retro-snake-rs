mod sound;

use macroquad::prelude::*;
use snake_core::{
    Achievement, Direction, GameConfig, GameStatus, PowerUpKind, RetroTheme, SnakeGame, ThemeId,
    TickEvent,
};
use sound::RetroSound;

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
        window_height: 780,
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

struct FloatingPopup {
    grid_x: f32,
    grid_y: f32,
    text: String,
    ttl: f32,
    max_ttl: f32,
}

struct PixelParticle {
    grid_x: f32,
    grid_y: f32,
    vx: f32,
    vy: f32,
    ttl: f32,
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

    let font_size = (rect.h * 0.42).clamp(12.0, 19.0);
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

fn spawn_eat_burst(particles: &mut Vec<PixelParticle>, gx: f32, gy: f32) {
    let dirs = [
        (-2.2, -1.8),
        (2.2, -1.8),
        (-2.0, 2.0),
        (2.0, 2.0),
        (0.0, -2.6),
        (2.6, 0.0),
    ];
    for (vx, vy) in dirs {
        particles.push(PixelParticle {
            grid_x: gx + 0.5,
            grid_y: gy + 0.5,
            vx,
            vy,
            ttl: 0.35,
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn high_score_path() -> std::path::PathBuf {
    std::env::temp_dir().join("retro_snake_2000s_hi.txt")
}

#[cfg(not(target_arch = "wasm32"))]
fn load_high_score() -> u32 {
    std::fs::read_to_string(high_score_path())
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0)
}

#[cfg(target_arch = "wasm32")]
fn load_high_score() -> u32 {
    0
}

#[cfg(not(target_arch = "wasm32"))]
fn save_high_score(score: u32) {
    let _ = std::fs::write(high_score_path(), score.to_string());
}

#[cfg(target_arch = "wasm32")]
fn save_high_score(_score: u32) {}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = SnakeGame::new(GameConfig::default());
    game.high_score = load_high_score();
    let mut theme_id = ThemeId::NokiaLcd;
    let mut sfx = RetroSound::init().await;
    let mut scanlines = true;
    let mut prev_high_score = game.high_score;

    let mut accumulator = 0.0f32;
    let mut flash_timer = 0.0f32;
    let mut shake_timer = 0.0f32;
    let mut toast: Option<(String, f32)> = None;
    let mut popups: Vec<FloatingPopup> = Vec::new();
    let mut particles: Vec<PixelParticle> = Vec::new();
    let mut swipe_start: Option<(f32, f32)> = None;

    loop {
        let dt = get_frame_time().min(0.1);
        let theme = RetroTheme::from_id(theme_id);

        if flash_timer > 0.0 {
            flash_timer = (flash_timer - dt).max(0.0);
        }
        if shake_timer > 0.0 {
            shake_timer = (shake_timer - dt).max(0.0);
        }
        if let Some((_, ref mut ttl)) = toast {
            *ttl -= dt;
            if *ttl <= 0.0 {
                toast = None;
            }
        }
        for p in &mut popups {
            p.ttl -= dt;
            p.grid_y -= dt * 1.4;
        }
        popups.retain(|p| p.ttl > 0.0);

        for pt in &mut particles {
            pt.ttl -= dt;
            pt.grid_x += pt.vx * dt;
            pt.grid_y += pt.vy * dt;
        }
        particles.retain(|pt| pt.ttl > 0.0);

        // Keyboard input
        if is_key_pressed(KeyCode::T) {
            theme_id = theme_id.next();
        }
        if is_key_pressed(KeyCode::C) {
            scanlines = !scanlines;
        }
        if is_key_pressed(KeyCode::V) {
            sfx.muted = !sfx.muted;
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
                    popups.clear();
                    particles.clear();
                }
                GameStatus::Paused => game.toggle_pause(),
                GameStatus::Playing => {}
            }
        }

        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            if game.queue_direction(Direction::Up) {
                sfx.play_turn();
            }
        } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            if game.queue_direction(Direction::Down) {
                sfx.play_turn();
            }
        } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            if game.queue_direction(Direction::Left) {
                sfx.play_turn();
            }
        } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            if game.queue_direction(Direction::Right) {
                sfx.play_turn();
            }
        }

        // Fixed-timestep simulation
        if game.status == GameStatus::Playing {
            accumulator += dt;
            let interval = game.tick_interval_secs();
            while accumulator >= interval {
                accumulator -= interval;
                let ev = game.tick();
                match ev {
                    TickEvent::AteFood => {
                        flash_timer = 0.12;
                        sfx.play_eat();
                        if let Some(head) = game.snake.front() {
                            spawn_eat_burst(&mut particles, head.x as f32, head.y as f32);
                            let label = if game.combo > 1 {
                                format!("+{} x{}", game.last_points_earned, game.combo)
                            } else {
                                format!("+{}", game.last_points_earned)
                            };
                            popups.push(FloatingPopup {
                                grid_x: head.x as f32,
                                grid_y: head.y as f32,
                                text: label,
                                ttl: 0.75,
                                max_ttl: 0.75,
                            });
                        }
                    }
                    TickEvent::AteBonusFood => {
                        flash_timer = 0.20;
                        sfx.play_bonus();
                        if let Some(head) = game.snake.front() {
                            spawn_eat_burst(&mut particles, head.x as f32, head.y as f32);
                            popups.push(FloatingPopup {
                                grid_x: head.x as f32,
                                grid_y: head.y as f32,
                                text: format!("+{} BONUS!", game.last_points_earned),
                                ttl: 0.95,
                                max_ttl: 0.95,
                            });
                        }
                    }
                    TickEvent::AtePowerUp(kind) => {
                        flash_timer = 0.22;
                        sfx.play_power_up();
                        if let Some(head) = game.snake.front() {
                            spawn_eat_burst(&mut particles, head.x as f32, head.y as f32);
                            let label = match kind {
                                PowerUpKind::Shield => "SHIELD +1",
                                PowerUpKind::SlowMo => "SLOW-MO!",
                                PowerUpKind::DoubleScore => "2X SCORE!",
                            };
                            popups.push(FloatingPopup {
                                grid_x: head.x as f32,
                                grid_y: head.y as f32,
                                text: label.to_owned(),
                                ttl: 1.0,
                                max_ttl: 1.0,
                            });
                        }
                    }
                    TickEvent::ShieldSaved => {
                        shake_timer = 0.16;
                        flash_timer = 0.18;
                        sfx.play_shield_save();
                        if let Some(head) = game.snake.front() {
                            spawn_eat_burst(&mut particles, head.x as f32, head.y as f32);
                            popups.push(FloatingPopup {
                                grid_x: head.x as f32,
                                grid_y: head.y as f32,
                                text: "SHIELD SAVE!".to_owned(),
                                ttl: 0.95,
                                max_ttl: 0.95,
                            });
                        }
                    }
                    TickEvent::GameOver => {
                        shake_timer = 0.28;
                        sfx.play_game_over();
                    }
                    TickEvent::Moved | TickEvent::Ignored => {}
                }
                if let Some(ach) = game.recent_unlock {
                    toast = Some((ach.title().to_owned(), 2.4));
                }
                if game.status != GameStatus::Playing {
                    break;
                }
            }
        }

        // Layout calculation + screen shake offset
        let sw = screen_width();
        let sh = screen_height();
        clear_background(rgb(theme.shell_bg));

        let shake_x = if shake_timer > 0.0 {
            ((get_time() * 90.0).sin() as f32) * 5.0 * (shake_timer / 0.28)
        } else {
            0.0
        };
        let shake_y = if shake_timer > 0.0 {
            ((get_time() * 110.0).cos() as f32) * 4.0 * (shake_timer / 0.28)
        } else {
            0.0
        };

        let shell_w = (sw - 24.0).clamp(300.0, 500.0);
        let shell_h = (sh - 24.0).clamp(500.0, 770.0);
        let shell_x = (sw - shell_w) * 0.5 + shake_x;
        let shell_y = (sh - shell_h) * 0.5 + shake_y;

        // Handheld shell, speaker grille & signal/battery header
        draw_rectangle(shell_x, shell_y, shell_w, shell_h, rgb(theme.bezel_bg));
        draw_rectangle_lines(
            shell_x,
            shell_y,
            shell_w,
            shell_h,
            3.0,
            rgba(theme.accent, 145),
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
        // Signal bars (left) & Battery icon (right) on bezel
        for b in 0..4 {
            let bh = 4.0 + b as f32 * 2.5;
            draw_rectangle(
                shell_x + 22.0 + b as f32 * 5.0,
                grille_y + 5.0 - bh,
                3.0,
                bh,
                rgba(theme.accent, 170),
            );
        }
        let bat_x = shell_x + shell_w - 44.0;
        draw_rectangle_lines(
            bat_x,
            grille_y - 5.0,
            20.0,
            10.0,
            1.5,
            rgba(theme.accent, 180),
        );
        draw_rectangle(
            bat_x + 20.0,
            grille_y - 2.5,
            2.5,
            5.0,
            rgba(theme.accent, 180),
        );
        draw_rectangle(
            bat_x + 2.0,
            grille_y - 3.0,
            15.0,
            6.0,
            rgba(theme.accent, 170),
        );

        // LCD Screen area
        let pad = 20.0;
        let lcd_x = shell_x + pad;
        let lcd_y = shell_y + 36.0;
        let lcd_w = shell_w - pad * 2.0;
        let hud_h = 34.0;
        let keypad_h = 208.0;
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
        let combo_tag = if game.combo > 1 {
            format!(" x{}", game.combo)
        } else {
            String::new()
        };
        let buff_tag = if let Some(active) = game.active_power_up {
            format!(" {}", active.kind.label())
        } else if game.shield_charges > 0 {
            format!(" SHD:{}", game.shield_charges)
        } else {
            String::new()
        };
        let hud_text = format!(
            "SCR:{:04}{} HI:{:04} {} S{}{}",
            game.score,
            combo_tag,
            game.high_score,
            game.config.mode.label().to_uppercase(),
            game.config.speed_level,
            buff_tag
        );
        draw_text(
            &hud_text,
            lcd_x + 10.0,
            lcd_y + 22.0,
            16.5,
            rgb(theme.text_primary),
        );
        if game.combo > 0 && game.combo_ticks_remaining > 0 {
            let combo_ratio = (game.combo_ticks_remaining as f32 / 24.0).clamp(0.0, 1.0);
            draw_rectangle(
                lcd_x + 6.0,
                lcd_y + hud_h - 3.0,
                (lcd_w - 12.0) * combo_ratio,
                2.5,
                rgb(theme.food),
            );
        }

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

        // Draw Power-Up Pickup on Grid
        if let Some(item) = game.power_up {
            let px = gx + item.pos.x as f32 * cell_size;
            let py = gy + item.pos.y as f32 * cell_size;
            let blink = ((get_time() * 8.0).sin() * 0.5 + 0.5) as f32;
            let pad_p = 1.5 + blink * 1.2;
            draw_rectangle(
                px + pad_p,
                py + pad_p,
                (cell_size - pad_p * 2.0).max(4.0),
                (cell_size - pad_p * 2.0).max(4.0),
                rgb(theme.accent),
            );
            draw_rectangle_lines(
                px + 1.0,
                py + 1.0,
                (cell_size - 2.0).max(4.0),
                (cell_size - 2.0).max(4.0),
                1.5,
                rgb(theme.text_primary),
            );
            let tag = item.kind.short_tag();
            let font_sz = (cell_size * 0.65).clamp(9.0, 15.0);
            let td = measure_text(tag, None, font_sz as u16, 1.0);
            draw_text(
                tag,
                px + (cell_size - td.width) * 0.5,
                py + (cell_size + td.height) * 0.5 - 1.0,
                font_sz,
                rgb(theme.screen_bg),
            );
        }

        // Draw Active Power-Up timer bar beneath grid
        if let Some(active) = game.active_power_up {
            let ratio =
                (active.ticks_remaining as f32 / active.max_ticks.max(1) as f32).clamp(0.0, 1.0);
            draw_rectangle(
                gx,
                gy + grid_h + 3.0,
                grid_w * ratio,
                3.0,
                rgb(theme.accent),
            );
        }

        // Draw Snake (with directional eyes, animated tongue, and tapered tail)
        let snake_len = game.snake.len();
        for (idx, seg) in game.snake.iter().enumerate() {
            let sx = gx + seg.x as f32 * cell_size;
            let sy = gy + seg.y as f32 * cell_size;
            let inset = if idx == 0 {
                1.0
            } else if idx + 1 == snake_len {
                3.5
            } else {
                2.0
            };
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

            if idx == 0 && game.shield_charges > 0 {
                let aura_alpha = (160.0 + (get_time() * 7.0).sin() as f32 * 70.0) as u8;
                draw_rectangle_lines(
                    sx - 1.5,
                    sy - 1.5,
                    cell_size + 3.0,
                    cell_size + 3.0,
                    2.0,
                    rgba(theme.accent, aura_alpha),
                );
            }

            if idx == 0 && cell_size >= 8.0 {
                let blinking = (get_time() * 0.9).sin() > 0.95;
                let eye_r = if blinking {
                    0.8
                } else {
                    (cell_size * 0.11).max(1.5)
                };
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

                let (dx, dy) = game.direction.delta();
                let ahead_x = seg.x + dx;
                let ahead_y = seg.y + dy;
                let food_ahead = (ahead_x == game.food.x && ahead_y == game.food.y)
                    || game
                        .bonus_food
                        .map(|b| b.pos.x == ahead_x && b.pos.y == ahead_y)
                        .unwrap_or(false);

                if food_ahead && game.status == GameStatus::Playing {
                    let mx = sx + cell_size * 0.5 + dx as f32 * cell_size * 0.36;
                    let my = sy + cell_size * 0.5 + dy as f32 * cell_size * 0.36;
                    draw_circle(mx, my, (cell_size * 0.16).max(2.0), rgb(theme.screen_bg));
                } else if game.status == GameStatus::Playing && ((get_time() * 4.0).sin() > 0.35) {
                    let tx0 = sx + cell_size * 0.5 + dx as f32 * cell_size * 0.45;
                    let ty0 = sy + cell_size * 0.5 + dy as f32 * cell_size * 0.45;
                    let tx1 = tx0 + dx as f32 * cell_size * 0.25;
                    let ty1 = ty0 + dy as f32 * cell_size * 0.25;
                    draw_line(tx0, ty0, tx1, ty1, 1.8, rgb(theme.food));
                }
            }
        }

        // Eat sparkle particles
        for pt in &particles {
            let px = gx + pt.grid_x * cell_size;
            let py = gy + pt.grid_y * cell_size;
            let alpha = ((pt.ttl / 0.35) * 255.0).clamp(0.0, 255.0) as u8;
            draw_rectangle(px - 2.0, py - 2.0, 4.0, 4.0, rgba(theme.food, alpha));
        }

        // Floating score popups
        for p in &popups {
            let px = gx + p.grid_x * cell_size;
            let py = gy + p.grid_y * cell_size;
            let alpha = ((p.ttl / p.max_ttl) * 255.0).clamp(0.0, 255.0) as u8;
            draw_text(&p.text, px, py, 15.0, rgba(theme.text_primary, alpha));
        }

        // Achievement Toast Banner
        if let Some((ref title, ttl)) = toast {
            let alpha = ((ttl * 2.0).min(1.0) * 230.0) as u8;
            draw_rectangle(
                gx + 8.0,
                gy + 6.0,
                grid_w - 16.0,
                22.0,
                rgba(theme.text_primary, alpha),
            );
            let t_dim = measure_text(title, None, 14, 1.0);
            draw_text(
                title,
                gx + (grid_w - t_dim.width) * 0.5,
                gy + 21.0,
                14.0,
                rgb(theme.screen_bg),
            );
        }

        // Overlays (Menu / Paused / Game Over)
        if game.status != GameStatus::Playing {
            if game.high_score > prev_high_score {
                prev_high_score = game.high_score;
                save_high_score(game.high_score);
            }
            draw_rectangle(gx, gy, grid_w, grid_h, rgba(theme.screen_bg, 215));
            let go_sub1;
            let go_sub2;
            let (title, sub1, sub2) = match game.status {
                GameStatus::Menu => (
                    "SNAKE 2000s",
                    "Press SPACE / ENTER or START",
                    "[M] Mode [L] Maze [1-5] Spd [C] Scan",
                ),
                GameStatus::Paused => (
                    "PAUSED",
                    "Press P / SPACE to Resume",
                    "[M] Mode [L] Maze [T] Theme [V] SFX",
                ),
                GameStatus::GameOver => {
                    go_sub1 = format!(
                        "SCR:{}  BEST:{}  LEN:{}  ACH:{}/{}",
                        game.score,
                        game.high_score,
                        game.snake.len(),
                        game.unlocked_achievements.len(),
                        Achievement::ALL.len()
                    );
                    go_sub2 = "Press SPACE / START to Play Again".to_owned();
                    ("GAME OVER", go_sub1.as_str(), go_sub2.as_str())
                }
                GameStatus::Playing => ("", "", ""),
            };

            let t_dim = measure_text(title, None, 28, 1.0);
            draw_text(
                title,
                gx + (grid_w - t_dim.width) * 0.5,
                gy + grid_h * 0.38,
                28.0,
                rgb(theme.text_primary),
            );
            let s1_dim = measure_text(sub1, None, 15, 1.0);
            draw_text(
                sub1,
                gx + (grid_w - s1_dim.width) * 0.5,
                gy + grid_h * 0.52,
                15.0,
                rgb(theme.text_primary),
            );
            let s2_dim = measure_text(sub2, None, 13, 1.0);
            draw_text(
                sub2,
                gx + (grid_w - s2_dim.width) * 0.5,
                gy + grid_h * 0.64,
                13.0,
                rgb(theme.text_muted),
            );
        }

        // Subtle 2000s LCD scanlines overlay
        if scanlines {
            let mut sy = lcd_y;
            while sy < lcd_y + lcd_h {
                draw_line(lcd_x, sy, lcd_x + lcd_w, sy, 1.0, rgba(theme.bezel_bg, 18));
                sy += 3.0;
            }
        }

        // Handheld Keypad (D-Pad + Action Buttons)
        let kp_y = lcd_y + lcd_h + 14.0;
        let btn_bg = rgb(theme.shell_bg);
        let btn_border = rgba(theme.accent, 180);
        let btn_fg = rgb(theme.accent);

        // D-Pad on the left
        let dpad_cx = shell_x + shell_w * 0.28;
        let dpad_cy = kp_y + 92.0;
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
            if game.queue_direction(Direction::Up) {
                sfx.play_turn();
            }
        }
        if draw_button(&down_btn, "v", btn_bg, btn_border, btn_fg) {
            if game.queue_direction(Direction::Down) {
                sfx.play_turn();
            }
        }
        if draw_button(&left_btn, "<", btn_bg, btn_border, btn_fg) {
            if game.queue_direction(Direction::Left) {
                sfx.play_turn();
            }
        }
        if draw_button(&right_btn, ">", btn_bg, btn_border, btn_fg) {
            if game.queue_direction(Direction::Right) {
                sfx.play_turn();
            }
        }

        // Action buttons on the right
        let act_x = shell_x + shell_w * 0.55;
        let act_w = shell_w * 0.37;
        let half_w = (act_w - 6.0) * 0.5;
        let start_btn = ButtonRect {
            x: act_x,
            y: kp_y + 6.0,
            w: act_w,
            h: 34.0,
        };
        let pause_btn = ButtonRect {
            x: act_x,
            y: kp_y + 46.0,
            w: half_w,
            h: 32.0,
        };
        let spd_btn = ButtonRect {
            x: act_x + half_w + 6.0,
            y: kp_y + 46.0,
            w: half_w,
            h: 32.0,
        };
        let mode_btn = ButtonRect {
            x: act_x,
            y: kp_y + 84.0,
            w: half_w,
            h: 32.0,
        };
        let sfx_btn = ButtonRect {
            x: act_x + half_w + 6.0,
            y: kp_y + 84.0,
            w: half_w,
            h: 32.0,
        };
        let maze_btn = ButtonRect {
            x: act_x,
            y: kp_y + 122.0,
            w: act_w,
            h: 32.0,
        };
        let theme_btn = ButtonRect {
            x: act_x,
            y: kp_y + 160.0,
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
                popups.clear();
                particles.clear();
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
            game.config.mode.label(),
            btn_bg,
            btn_border,
            btn_fg,
        ) {
            let next_mode = game.config.mode.toggle();
            game.set_mode(next_mode);
        }
        if draw_button(
            &sfx_btn,
            if sfx.muted { "SFX:OFF" } else { "SFX:ON" },
            btn_bg,
            btn_border,
            btn_fg,
        ) {
            sfx.muted = !sfx.muted;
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
                    let queued = if dx.abs() > dy.abs() {
                        if dx > 0.0 {
                            game.queue_direction(Direction::Right)
                        } else {
                            game.queue_direction(Direction::Left)
                        }
                    } else if dy > 0.0 {
                        game.queue_direction(Direction::Down)
                    } else {
                        game.queue_direction(Direction::Up)
                    };
                    if queued {
                        sfx.play_turn();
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
