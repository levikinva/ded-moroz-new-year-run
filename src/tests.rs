use crate::{art::Screen, game::*};
#[test]
fn preview() {
    let mut g = Game::new();
    let mut screen = Screen::new();
    for (mode, file) in [
        (Mode::Title, "target/title.png"),
        (Mode::Play, "target/play.png"),
        (Mode::Play, "target/pipes.png"),
    ] {
        g.mode = mode;
        if file.ends_with("pipes.png") {
            g.cam = 314;
            g.p.x = 380.;
        }
        screen.paint(&g, 77);
        screen.0.bytes = screen
            .0
            .bytes
            .chunks_exact(1280)
            .rev()
            .flatten()
            .copied()
            .collect();
        screen.0.export_png(file);
    }
}

fn start() -> Game {
    let mut g = Game::new();
    g.mode = Mode::Play;
    g
}

// По десять кадров на символ. J — прыжок, H — удержание, S — короткое нажатие.
fn follow(g: &mut Game, route: &str, frames: usize) {
    for (index, c) in route.chars().enumerate() {
        for i in 0..if index + 1 == route.len() { frames } else { 10 } {
            g.step(Input {
                dir: match c {
                    'W' => 0,
                    'L' | 'A' => -1,
                    _ => 1,
                },
                run: true,
                jump: i == 0 && matches!(c, 'J' | 'S' | 'A'),
                held: matches!(c, 'J' | 'H' | 'A') || c == 'S' && i < 4,
                ..Default::default()
            });
        }
    }
}
#[test]
fn run_to_finish() {
    let mut g = start();
    follow(
        &mut g,
        "RRRJRJRJHRJRJRJRJRJRJHRJRJRJRRJHHRJRJRJRJRJRJRRRJRJRJRJRJHRJRRJRJHHRJRJRJRRJHRJRJRJHHRJRJRJRJRJRJRJRJRJRJRJRSRSJHRJRJRJRJRJR",
        10,
    );
    assert_eq!(g.mode, Mode::Finish);
    for _ in 0..FINISH_END {
        g.step(Input::default());
    }
    assert_eq!(g.mode, Mode::Win);
    assert_eq!(g.lives, 3);
}
#[test]
fn secret_route() {
    let mut g = start();
    follow(&mut g, "RRRJRJRJHRJRJRJRJRJRJHRJRJRJRRJHHRJR", 7);
    for _ in 0..32 {
        g.step(Input {
            down: true,
            ..Default::default()
        });
    }
    assert!(g.underground());
    let mut screen = Screen::new();
    screen.paint(&g, 77);
    screen.0.bytes = screen
        .0
        .bytes
        .chunks_exact(1280)
        .rev()
        .flatten()
        .copied()
        .collect();
    screen.0.export_png("target/underground.png");
    let before = g.toys;
    assert_eq!(g.actors.len(), 19);
    follow(&mut g, "JHRWJRJLLLLAR", 10);
    assert_eq!(g.toys, before + 19);
    for i in 0..350 {
        g.step(Input {
            dir: 1,
            jump: i % 60 == 0 && g.p.y > 176.,
            held: i % 60 < 32,
            ..Default::default()
        });
        if !g.underground() && g.passage.is_none() {
            break;
        }
    }
    assert!(!g.underground());
    assert_eq!(g.p.x, 2624.);

    follow(&mut g, "RJHHRJHHRJRJHHRJRJRJRJR", 10);
    assert_eq!(g.mode, Mode::Finish);
    for _ in 0..FINISH_END {
        g.step(Input::default());
    }
    assert_eq!(g.mode, Mode::Win);
    assert_eq!(g.lives, 3);
}
#[test]
fn trees_and_shot() {
    let mut g = start();
    g.actors.clear();
    for (x, kind, size) in [(21, Kind::Tree, 1), (78, Kind::Magic, 2)] {
        g.p.x = (x * 16 + 8) as f32;
        g.p.y = 208.;
        g.p.ground = true;
        g.p.vy = 0.;
        for i in 0..35 {
            g.step(Input {
                jump: i == 0,
                held: true,
                ..Default::default()
            })
        }
        assert!(g.actors.iter().any(|a| a.kind == kind));
        let b = g.actors.iter().find(|a| a.kind == kind).unwrap().b;
        g.p.x = b.x;
        g.p.y = b.y;
        g.p.vy = 0.;
        g.step(Input::default());
        assert_eq!(g.size, size);
    }
    g.p.x = 1280.;
    g.p.y = 208.;
    g.actors.push(Actor {
        kind: Kind::Snow,
        b: Body {
            x: 1316.,
            y: 208.,
            ..Default::default()
        },
        age: 1,
    });
    for i in 0..15 {
        g.step(Input {
            fire: i == 0,
            ..Default::default()
        })
    }
    assert!(!g.actors.iter().any(|a| a.kind == Kind::Snow));
    assert_eq!(g.score, 2100);
}
#[test]
fn checkpoint() {
    let mut g = start();
    g.p.x = 1705.;
    g.p.y = 257.;
    for _ in 0..101 {
        g.step(Input::default())
    }
    assert_eq!(g.mode, Mode::Play);
    assert_eq!(g.lives, 2);
    assert_eq!(g.p.x, 1288.);
}
#[test]
fn jump_height() {
    let peak = |hold: bool| {
        let mut g = start();
        let mut y = 208f32;
        for i in 0..50 {
            g.step(Input {
                jump: i == 0,
                held: hold,
                ..Default::default()
            });
            y = y.min(g.p.y)
        }
        y
    };
    assert!(peak(true) + 25. < peak(false));
}

#[test]
fn pipes_block_and_support_player() {
    let mut g = start();
    g.actors.clear();
    g.p.x = 432.;
    for _ in 0..20 {
        g.step(Input {
            dir: 1,
            ..Default::default()
        })
    }
    assert_eq!(g.p.x, 442.);
    for i in 0..55 {
        g.step(Input {
            dir: if i < 14 { 1 } else { 0 },
            jump: i == 0,
            held: true,
            ..Default::default()
        });
    }
    assert!(g.p.ground);
    assert_eq!(g.p.y, 176.);
}

#[test]
fn level_layout() {
    use crate::level::Tile::*;
    let g = start();
    assert_eq!(g.map[&(197, 3)], FlagTop);
    assert_eq!(g.map[&(64, 8)], Hidden1Up);
    assert_eq!(g.map[&(94, 9)], MultiCoinBrick(10));
    assert_eq!(g.map[&(101, 9)], StarBrick);
    assert_eq!(g.actors.iter().filter(|a| a.kind == Kind::Snow).count(), 16);
    assert_eq!(g.actors.iter().filter(|a| a.kind == Kind::Guard).count(), 1);
    for x in 0..224 {
        for y in [13, 14] {
            assert_eq!(
                g.map.contains_key(&(x, y)),
                !matches!(x, 69 | 70 | 86 | 87 | 88 | 153 | 154)
            );
        }
    }
    for x in [28, 38, 46, 57, 163, 179] {
        assert!(
            g.map
                .iter()
                .any(|(&(col, _), &tile)| col == x && tile == PipeTopLeft)
        );
    }
}

#[test]
fn special_bricks() {
    use crate::level::Tile::*;
    let mut g = start();
    g.actors.clear();
    g.p.x = 64. * 16. + 8.;
    for i in 0..60 {
        g.step(Input {
            jump: i == 0,
            held: true,
            ..Default::default()
        });
    }
    assert_eq!(g.map[&(64, 8)], Used);
    let gift = g.actors.iter().find(|a| a.kind == Kind::Life).unwrap().b;
    g.p.x = gift.x;
    g.p.y = gift.y;
    g.step(Input::default());
    assert_eq!(g.lives, 4);
    g.p.x = 94. * 16. + 8.;
    for n in 1..=11 {
        for i in 0..45 {
            g.step(Input {
                jump: i == 0,
                held: true,
                ..Default::default()
            })
        }
        assert_eq!(g.toys, n.min(10));
    }
    assert_eq!(g.map[&(94, 9)], Used);
}

#[test]
fn level_preview() {
    // Четыре полосы по 56 блоков без интерфейса.
    let mut g = start();
    let mut screen = Screen::new();
    let mut overview = macroquad::prelude::Image {
        width: 896,
        height: 832,
        bytes: vec![0; 896 * 832 * 4],
    };
    for row in 0..4 {
        for offset in [0, 320, 640] {
            g.cam = (row * 896 + offset) as i32;
            screen.paint(&g, 77);
            let bytes = 4 * 320.min(896 - offset);
            for y in 0..208 {
                let from = (32 + y) * 320 * 4;
                let to = ((831 - row * 208 - y) * 896 + offset) * 4;
                overview.bytes[to..to + bytes].copy_from_slice(&screen.0.bytes[from..from + bytes]);
            }
        }
    }
    overview.export_png("target/level.png");
}

#[test]
fn guard_and_shell() {
    let mut g = start();
    g.actors.retain(|a| a.kind == Kind::Guard);
    let x = g.actors[0].b.x;
    g.cam = x as i32 - 100;
    g.p.x = x;
    g.p.y = 185.;
    g.p.vy = 2.;
    g.p.ground = false;
    g.step(Input::default());
    assert!(g.actors[0].kind == Kind::Shell);
    assert_eq!(g.actors[0].b.vx, 0.);
    g.p.x = x - 10.;
    g.p.y = 208.;
    g.p.vy = 0.;
    for _ in 0..10 {
        g.step(Input::default());
    }
    assert!(g.actors[0].b.vx > 0.);
    g.actors.push(Actor {
        kind: Kind::Snow,
        b: Body {
            x: x + 29.,
            y: 208.,
            ..Default::default()
        },
        age: 1,
    });
    for _ in 0..8 {
        g.step(Input::default());
    }
    assert!(g.actors[1].kind == Kind::Shard);
    assert_eq!(g.lives, 3);
}

fn at_flag() -> Game {
    let mut g = start();
    g.p.x = crate::level::FLAG as f32 - 7.;
    g.cam = g.p.x as i32 - 122;
    g.p.y = 84.;
    g.p.ground = false;
    g.p.vx = 2.;
    g.p.vy = 1.;
    g.step(Input {
        dir: 1,
        ..Default::default()
    });
    g
}

#[test]
fn tricolor_stays_at_top_during_slide() {
    let mut g = at_flag();
    let mut screen = Screen::new();
    for frame in 0..=SLIDE_END {
        screen.paint(&g, frame);
        let x = (crate::level::FLAG - g.cam + 12) as usize;
        for (y, rgb) in [
            (65, [255, 255, 255]),
            (71, [0, 57, 166]),
            (77, [213, 43, 30]),
        ] {
            let offset = (y * 320 + x) * 4;
            assert_eq!(&screen.0.bytes[offset..offset + 3], &rgb, "frame {frame}");
        }
        g.step(Input::default());
    }
}

#[test]
fn finale_sequence() {
    use crate::sound::Fx;
    let mut g = at_flag();
    assert_eq!(g.mode, Mode::Finish);
    assert!(matches!(g.fx.as_slice(), [Fx::Flagpole]));
    let (score, time) = (g.score, g.time);
    g.fx.clear();
    let mut bursts = vec![];
    let mut fanfare = vec![];
    for frame in 1..=FINISH_END {
        let old = g.p;
        g.step(Input {
            dir: -1,
            fire: true,
            jump: true,
            ..Default::default()
        });
        assert_eq!((g.score, g.time), (score, time));
        if frame <= SLIDE_END {
            assert_eq!(g.p.x, old.x);
            assert!(g.p.y > old.y);
        }
        if frame == SLIDE_END {
            assert_eq!(g.p.y, 208.);
        }
        if frame >= AT_DOOR {
            assert_eq!(g.p.x, crate::level::DOOR as f32);
        }
        for fx in g.fx.drain(..) {
            match fx {
                Fx::Firework => {
                    assert!(frame > INSIDE);
                    bursts.push(frame);
                }
                Fx::Complete => fanfare.push(frame),
                _ => panic!("Лишний звук в финале"),
            }
        }
        assert_eq!(
            g.mode,
            if frame == FINISH_END {
                Mode::Win
            } else {
                Mode::Finish
            }
        );
    }
    assert_eq!(bursts, BURSTS.map(|b| b.0));
    assert_eq!(fanfare, [42]);
}

#[test]
#[ignore = "Запись кадров финала"]
fn render_finish() {
    use std::io::Write;
    let mut g = at_flag();
    let mut screen = Screen::new();
    let mut file = std::io::BufWriter::new(std::fs::File::create("target/finish.rgba").unwrap());
    for t in 0..480 {
        screen.paint(&g, t);
        file.write_all(&screen.0.bytes).unwrap();
        g.step(Input::default());
    }
}
