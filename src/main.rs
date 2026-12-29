#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod art;
mod chip;
mod coin;
mod game;
mod jump;
mod level;
mod music;
mod sound;
use game::{Game, Input, Mode};
use macroquad::prelude::*;

fn config() -> Conf {
    Conf {
        window_title: "Дед Мороз — Новогодний забег · Зимний ритм".into(),
        window_width: 960,
        window_height: 720,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    use KeyCode::*;
    let mut screen = art::Screen::new();
    let texture = Texture2D::from_image(&screen.0);
    texture.set_filter(FilterMode::Nearest);
    let mut bank = sound::Bank::new();
    let mut g = Game::new();
    let mut lag = 0.;
    let mut muted = false;
    let mut music = true;
    let mut fullscreen = false;
    let mut k = Input::default();
    loop {
        if is_key_pressed(F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen)
        }
        if is_key_pressed(M) {
            muted = !muted;
            if muted {
                bank.silence_effects()
            }
        }
        if is_key_pressed(KeyCode::B) {
            music = !music;
        }
        if is_key_pressed(Enter) && matches!(g.mode, Mode::Title | Mode::Win | Mode::Over) {
            g = Game::new();
            g.mode = Mode::Play;
        }
        if is_key_pressed(P) || is_key_pressed(Escape) {
            g.mode = match g.mode {
                Mode::Play => Mode::Pause,
                Mode::Pause => Mode::Play,
                m => m,
            };
        }
        k.dir = (is_key_down(Right) || is_key_down(D)) as i32
            - (is_key_down(Left) || is_key_down(A)) as i32;
        k.down = is_key_down(Down) || is_key_down(S);
        k.jump |= [Z, Space, Up, W].into_iter().any(is_key_pressed);
        k.held = [Z, Space, Up, W].into_iter().any(is_key_down);
        k.fire |= [X, LeftShift, RightShift].into_iter().any(is_key_pressed);
        k.run = [X, LeftShift, RightShift].into_iter().any(is_key_down);
        lag += get_frame_time().min(0.1) * 60.;
        while lag >= 1. {
            g.step(k);
            k.jump = false;
            k.fire = false;
            lag -= 1.;
        }
        bank.music(if muted || !music {
            0.
        } else {
            match g.mode {
                Mode::Play => 0.29,
                Mode::Title => 0.20,
                _ => 0.,
            }
        });
        for fx in g.fx.drain(..) {
            if !muted {
                bank.play(fx)
            }
        }
        screen.paint(&g, (get_time() * 60.) as i32);
        texture.update(&screen.0);
        clear_background(BLACK);
        let scale = (screen_width() / 320.).min(screen_height() / 240.);
        let size = vec2(320., 240.) * scale;
        draw_texture_ex(
            &texture,
            (screen_width() - size.x) * 0.5,
            (screen_height() - size.y) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
        next_frame().await;
    }
}
#[cfg(test)]
mod tests;
