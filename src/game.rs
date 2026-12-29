use crate::level::{self, Map, Tile};
use crate::sound::Fx;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Title,
    Play,
    Pause,
    Dead,
    Over,
    Finish,
    Win,
}
#[derive(Default, Copy, Clone)]
pub struct Input {
    pub dir: i32,
    pub jump: bool,
    pub held: bool,
    pub run: bool,
    pub fire: bool,
    pub down: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Snow,
    Guard,
    Shell,
    Ornament,
    Tree,
    Magic,
    Life,
    Star,
    Ball,
    Pop,
    Shard,
}
#[derive(Default, Clone, Copy)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ground: bool,
}
impl Body {
    fn new(x: i32, y: i32) -> Self {
        Self {
            x: x as f32,
            y: y as f32,
            ..Self::default()
        }
    }
    fn overlaps(&self, b: Body, h: f32, bh: f32) -> bool {
        (self.x - b.x).abs() < 12. && self.y > b.y - bh && self.y - h < b.y
    }
}
pub struct Actor {
    pub b: Body,
    pub kind: Kind,
    pub age: i32,
}
#[derive(Clone, Copy)]
pub enum Passage {
    Down,
    Right,
    Up,
}

// Кадры финала при 60 Гц. Начало фонограммы содержит 0,525 с тишины.
pub const SLIDE_END: i32 = 66;
pub const LAND: i32 = 90;
pub const AT_DOOR: i32 = 144;
pub const INSIDE: i32 = 164;
pub const BURSTS: [(i32, i32, i32); 6] = [
    (198, 63, 90),
    (232, 162, 75),
    (266, 273, 76),
    (300, 71, 86),
    (334, 166, 80),
    (368, 62, 81),
];
pub const FINISH_END: i32 = 426;

pub struct Game {
    pub finish_frame: i32,
    grab_y: f32,
    surface: Option<(Map, Vec<Actor>)>,
    pub passage: Option<Passage>,
    pub mode: Mode,
    pub p: Body,
    pub facing: i32,
    pub size: i32,
    pub crouch: bool,
    pub inv: i32,
    pub star: i32,
    pub cam: i32,
    pub map: Map,
    pub actors: Vec<Actor>,
    pub tick: i32,
    pub score: i32,
    pub toys: i32,
    pub lives: i32,
    pub time: i32,
    pub fx: Vec<Fx>,
    pub bump: Option<(i32, i32, i32)>,
    pub throw: i32,
    death: i32,
    checkpoint: bool,
    buffer: i32,
    grace: i32,
}

fn collision(map: &Map, b: Body, h: i32) -> Option<(i32, i32)> {
    let left = ((b.x - 6.) / 16.).floor() as i32;
    let right = ((b.x + 5.999) / 16.).floor() as i32;
    let mid = (b.x / 16.).floor() as i32;
    for x in [mid, left + right - mid] {
        for y in ((b.y - h as f32) / 16.).floor() as i32..=((b.y - 0.001) / 16.).floor() as i32 {
            if map.get(&(x, y)).is_some_and(|t| t.solid()) {
                return Some((x, y));
            }
        }
    }
    None
}
fn motion(map: &Map, b: &mut Body, h: i32, player: bool) -> (bool, Option<(i32, i32)>) {
    b.x += b.vx;
    let wall = collision(map, *b, h);
    if let Some((x, _)) = wall {
        b.x = if b.vx > 0. {
            (x * 16 - 6) as f32
        } else {
            (x * 16 + 22) as f32
        };
    }
    b.ground = false;
    let old_top = b.y - h as f32;
    b.y += b.vy;
    let mut head = None;
    let hidden = || {
        if player && b.vy < 0. {
            let row = ((b.y - h as f32) / 16.).floor() as i32;
            if old_top >= ((row + 1) * 16) as f32 {
                for dx in [0., -5.99, 5.99] {
                    let key = (((b.x + dx) / 16.).floor() as i32, row);
                    if map.get(&key) == Some(&Tile::Hidden1Up) {
                        return Some(key);
                    }
                }
            }
        }
        None
    };
    if let Some((x, y)) = collision(map, *b, h).or_else(hidden) {
        if b.vy < 0. {
            head = Some((x, y));
            b.y = (y * 16 + 16 + h) as f32
        } else {
            b.y = (y * 16) as f32;
            b.ground = true
        }
        b.vy = 0.;
    }
    (wall.is_some(), head)
}
impl Game {
    pub fn new() -> Self {
        let mut g = Self {
            mode: Mode::Title,
            finish_frame: 0,
            grab_y: 0.,
            p: Body::new(40, 208),
            facing: 1,
            size: 0,
            crouch: false,
            inv: 0,
            star: 0,
            cam: 0,
            map: level::load(),
            surface: None,
            passage: None,
            actors: vec![],
            tick: 0,
            score: 0,
            toys: 0,
            lives: 3,
            time: 300 * 60,
            fx: vec![],
            bump: None,
            throw: 0,
            death: 0,
            checkpoint: false,
            buffer: 0,
            grace: 0,
        };
        g.p.ground = true;
        for (x, y) in level::SNOWMEN {
            g.spawn(Kind::Snow, x * 2 + 8, 208 - (y - 8) * 2, -0.57, 0.);
        }
        g.spawn(Kind::Guard, 856 * 2 + 8, 208, -0.55, 0.);
        g
    }
    fn spawn(&mut self, kind: Kind, x: i32, y: i32, vx: f32, vy: f32) {
        self.actors.push(Actor {
            kind,
            b: Body {
                vx,
                vy,
                ..Body::new(x, y)
            },
            age: 0,
        });
    }
    pub fn underground(&self) -> bool {
        self.surface.is_some()
    }
    fn enter_room(&mut self) {
        self.surface = Some((
            std::mem::replace(&mut self.map, level::underground()),
            std::mem::take(&mut self.actors),
        ));
        self.cam = -24;
        self.p = Body::new(40, 208);
        self.p.ground = true;
        self.facing = 1;
        self.passage = None;
        for (x, y, count) in [(33, 31, 7), (33, 47, 7), (41, 63, 5)] {
            for i in 0..count {
                self.spawn(Kind::Ornament, 2 * x + 7 + 16 * i, 208 - y * 2 + 12, 0., 0.);
            }
        }
    }
    fn travel(&mut self, k: Input) -> bool {
        use Passage::*;
        if self.passage.is_none() && self.p.ground {
            if !self.underground()
                && k.down
                && self.p.y == 144.
                && (self.p.x - level::ENTRANCE as f32).abs() <= 11.
            {
                self.p = Body::new(level::ENTRANCE, 144);
                self.passage = Some(Down);
            } else if self.underground()
                && k.dir > 0
                && self.p.y == 208.
                && self.p.x >= (level::SIDE_PIPE - 6) as f32
            {
                self.passage = Some(Right);
            }
            if self.passage.is_some() {
                self.fx.push(Fx::Shrink);
                self.crouch = false;
                self.bump = None;
                self.grace = 0;
                self.buffer = 0;
            }
        }
        match self.passage {
            None => return false,
            Some(Down) => {
                self.p.y += 1.;
                if self.p.y >= 176. {
                    self.enter_room()
                }
            }
            Some(Right) => {
                self.p.x += 1.;
                if self.p.x >= (level::SIDE_PIPE + 10) as f32 {
                    (self.map, self.actors) = self.surface.take().unwrap();
                    self.cam = level::EXIT - 100;
                    self.p = Body::new(level::EXIT, 208);
                    self.checkpoint = true;
                    self.passage = Some(Up);
                    self.fx.push(Fx::Shrink);
                }
            }
            Some(Up) => {
                self.p.y -= 1.;
                if self.p.y <= 176. {
                    self.p.ground = true;
                    self.passage = None;
                }
            }
        }
        true
    }
    fn collect(&mut self) {
        self.toys += 1;
        self.score += 200;
        self.fx.push(Fx::Toy);
        if self.toys == 100 {
            self.toys = 0;
            self.lives += 1;
        }
    }
    fn hit(&mut self, key: (i32, i32)) {
        let (x, y) = key;
        use Tile::*;
        let tile = self.map[&key];
        if !matches!(
            tile,
            QuestionPowerup | QuestionCoin | Brick | Hidden1Up | MultiCoinBrick(_) | StarBrick
        ) {
            return;
        }
        self.bump = Some((x, y, 9));
        match tile {
            QuestionPowerup | Hidden1Up | StarBrick => self.fx.push(Fx::Reveal),
            Brick if self.size > 0 => self.fx.push(Fx::Break),
            Brick => self.fx.push(Fx::Bump),
            _ => {}
        }
        for a in &mut self.actors {
            if matches!(a.kind, Kind::Snow | Kind::Guard | Kind::Shell)
                && (a.b.x - (x * 16 + 8) as f32).abs() < 14.
                && (a.b.y - (y * 16) as f32).abs() < 2.
            {
                a.kind = Kind::Shard;
                a.age = 0;
                a.b.vy = -3.;
                self.score += 100;
            }
        }
        if tile == Brick {
            if self.size > 0 {
                self.map.remove(&key);
                self.score += 50;
                for v in [-1.5, 1.5] {
                    for u in [-4., -2.] {
                        self.spawn(Kind::Shard, x * 16 + 8, y * 16, v, u);
                    }
                }
            }
            return;
        }
        self.map.insert(
            key,
            match tile {
                MultiCoinBrick(n) if n > 1 => MultiCoinBrick(n - 1),
                _ => Used,
            },
        );
        if matches!(tile, QuestionCoin | MultiCoinBrick(_)) {
            self.collect();
            self.spawn(Kind::Pop, x * 16 + 8, y * 16, 0., -4.);
        } else {
            let kind = match tile {
                Hidden1Up => Kind::Life,
                StarBrick => Kind::Star,
                _ if self.size == 0 => Kind::Tree,
                _ => Kind::Magic,
            };
            self.spawn(
                kind,
                x * 16 + 8,
                y * 16 + 16,
                if kind == Kind::Magic { 0. } else { 0.95 },
                0.,
            );
        }
    }
    fn die(&mut self) {
        self.mode = Mode::Dead;
        self.death = 100;
        self.lives -= 1;
        self.p.vy = -5.;
        self.fx.push(Fx::Death);
    }
    pub fn height(&self) -> i32 {
        if self.size > 0 && !self.crouch {
            29
        } else {
            15
        }
    }
    fn grab_flag(&mut self) {
        self.mode = Mode::Finish;
        self.score += self.time / 60 * 10 + (208 - self.p.y as i32).max(0) * 20;
        self.grab_y = self.p.y.clamp(70., 208.);
        self.p = Body::new(level::FLAG - 6, self.grab_y as i32);
        self.facing = 1;
        self.crouch = false;
        self.star = 0;
        self.inv = 0;
        self.throw = 0;
        self.bump = None;
        self.fx.push(Fx::Flagpole);
    }
    fn finish_step(&mut self) {
        self.finish_frame += 1;
        self.tick += 1;
        let frame = self.finish_frame;
        if frame == 42 {
            self.fx.push(Fx::Complete);
        }
        if frame <= SLIDE_END {
            self.p.y = self.grab_y + (208. - self.grab_y) * frame as f32 / SLIDE_END as f32;
        } else if frame <= LAND {
            let t = (frame - SLIDE_END) as f32 / (LAND - SLIDE_END) as f32;
            self.p.x = (level::FLAG - 6) as f32 + 28. * t;
            self.p.y = 208. - 64. * t * (1. - t);
        } else if frame <= AT_DOOR {
            let start = level::FLAG + 22;
            self.p.ground = true;
            self.p.vx = (level::DOOR - start) as f32 / (AT_DOOR - LAND) as f32;
            self.p.x = start as f32 + self.p.vx * (frame - LAND) as f32;
            self.cam = self.cam.max(self.p.x as i32 - 223);
        } else {
            self.p.vx = 0.;
            if BURSTS.iter().any(|&(at, _, _)| at == frame) {
                self.fx.push(Fx::Firework);
            }
            if frame >= FINISH_END {
                self.mode = Mode::Win;
            }
        }
    }
    pub fn step(&mut self, k: Input) {
        if self.mode == Mode::Finish {
            self.finish_step();
            return;
        }
        if self.mode == Mode::Dead {
            self.death -= 1;
            if self.death < 84 {
                self.p.y += self.p.vy;
                self.p.vy += 0.2;
            }
            if self.death == 0 {
                if self.lives == 0 {
                    self.mode = Mode::Over;
                    return;
                }
                let mut fresh = Self::new();
                fresh.mode = Mode::Play;
                fresh.score = self.score;
                fresh.lives = self.lives;
                fresh.toys = self.toys;
                if self.checkpoint {
                    fresh.p.x = 1288.;
                    fresh.cam = 1200;
                    fresh.checkpoint = true;
                }
                *self = fresh;
            }
            return;
        }
        if self.mode != Mode::Play {
            return;
        }
        self.tick += 1;
        self.time -= 1;
        self.inv = (self.inv - 1).max(0);
        self.star = (self.star - 1).max(0);
        self.throw = (self.throw - 1).max(0);
        self.bump = self
            .bump
            .and_then(|(x, y, t)| (t > 1).then_some((x, y, t - 1)));
        if self.time <= 0 {
            self.die();
            return;
        }
        if self.travel(k) {
            return;
        }
        let underground = self.underground();
        self.crouch = self.size > 0
            && ((k.down && self.p.ground) || collision(&self.map, self.p, 29).is_some());
        let h = self.height();
        let p = &mut self.p;
        let d = if self.crouch { 0 } else { k.dir };
        if d != 0 {
            self.facing = d;
            let speed = if k.run { 2.55 } else { 1.58 };
            let accel = if p.vx * (d as f32) < 0. {
                0.19
            } else if p.ground {
                0.095
            } else {
                0.068
            };
            p.vx += (d as f32 * speed - p.vx).clamp(-accel, accel);
        } else {
            let drag = if p.ground { 0.125 } else { 0.014 };
            p.vx -= p.vx.clamp(-drag, drag);
        }
        self.buffer = if k.jump { 5 } else { self.buffer - 1 };
        self.grace = if p.ground { 4 } else { self.grace - 1 };
        if self.buffer > 0 && self.grace > 0 {
            p.vy = if p.vx.abs() > 1.7 { -5.85 } else { -5.45 };
            self.buffer = 0;
            self.grace = 0;
            self.fx.push(Fx::Jump);
        }
        p.vy = (p.vy + if k.held && p.vy < 0. { 0.19 } else { 0.39 }).min(5.2);
        let (wall, head) = motion(&self.map, p, h, true);
        if wall {
            p.vx = 0.;
        }
        p.x = p.x.max(self.cam as f32 + 6.);
        if !underground {
            self.cam = self.cam.max(p.x as i32 - 122);
        }
        if p.x >= 1280. {
            self.checkpoint = true
        }
        if p.y > 256. {
            self.die();
            return;
        }
        if p.x + 6. >= level::FLAG as f32 && p.y >= 56. {
            self.grab_flag();
            return;
        }
        if let Some(key) = head {
            self.hit(key)
        }
        if k.fire
            && self.size == 2
            && !self.crouch
            && self.throw == 0
            && self.actors.iter().filter(|a| a.kind == Kind::Ball).count() < 2
        {
            self.spawn(
                Kind::Ball,
                self.p.x as i32,
                self.p.y as i32 - 17,
                3.7 * self.facing as f32,
                0.4,
            );
            self.throw = 12;
            self.fx.push(Fx::Shot);
        }
        self.update_actors();
    }

    fn update_actors(&mut self) {
        use Kind::*;
        let mut hurt = false;
        let mut pickups = 0;
        for a in &mut self.actors {
            let b = &mut a.b;
            if b.x > (self.cam + 340) as f32 || b.x < (self.cam - 16) as f32 {
                continue;
            }
            a.age += 1;
            match a.kind {
                Life | Star | Tree | Magic if a.age <= 16 => {
                    b.y -= 1.;
                    continue;
                }
                Life | Star | Snow | Guard | Shell | Tree | Ball => {
                    b.vy = (b.vy + 0.27).min(5.);
                    if motion(&self.map, b, if a.kind == Ball { 7 } else { 14 }, false).0 {
                        if a.kind == Ball {
                            a.age = -1;
                            continue;
                        }
                        b.vx = -b.vx;
                    }
                    if a.kind == Star && b.ground {
                        b.vy = -4.5;
                    }
                    if a.kind == Ball && b.ground {
                        b.vy = -2.65;
                    }
                }

                Pop | Shard => {
                    b.x += b.vx;
                    b.y += b.vy;
                    b.vy += 0.29;
                    if a.age > 28 {
                        a.age = -1;
                    }
                    continue;
                }
                _ => {}
            }
        }
        for i in 0..self.actors.len() {
            let rolling = self.actors[i].kind == Shell && self.actors[i].b.vx != 0.;
            if (!rolling && self.actors[i].kind != Ball) || self.actors[i].age < 0 {
                continue;
            }
            let ball = self.actors[i].b;
            for a in &mut self.actors {
                if (matches!(a.kind, Snow | Guard) || (!rolling && a.kind == Shell))
                    && ball.overlaps(
                        a.b,
                        if rolling { 14. } else { 8. },
                        if a.kind == Guard { 22. } else { 15. },
                    )
                {
                    a.kind = Shard;
                    a.age = 0;
                    a.b.vy = -3.;
                    self.score += 100;
                    self.fx.push(Fx::Stomp);
                    if !rolling {
                        self.actors[i].age = -1;
                    }
                    break;
                }
            }
        }
        let h = self.height() as f32;
        for a in &mut self.actors {
            if a.age < 0
                || !self
                    .p
                    .overlaps(a.b, h, if a.kind == Guard { 22. } else { 15. })
            {
                continue;
            }
            match a.kind {
                Life | Star if a.age > 16 => {
                    if a.kind == Life {
                        self.lives += 1;
                    } else {
                        self.star = 600;
                    }
                    self.fx.push(Fx::Grow);
                    a.age = -1;
                }
                Tree | Magic if a.age > 16 => {
                    self.size = self.size.max(if a.kind == Magic { 2 } else { 1 });
                    self.score += 1000;
                    self.fx.push(Fx::Grow);
                    a.age = -1;
                }
                Ornament => {
                    pickups += 1;
                    a.age = -1;
                }
                Snow | Guard | Shell if self.star > 0 => {
                    a.age = -1;
                    self.score += 100;
                    self.fx.push(Fx::Stomp);
                }
                Shell if a.age < 10 => {}
                Shell if a.b.vx == 0. => {
                    a.b.vx = if self.p.x < a.b.x { 3.4 } else { -3.4 };
                    a.age = 0;
                    self.fx.push(Fx::Stomp);
                }
                Snow | Guard | Shell => {
                    if self.p.vy > 0. && self.p.y <= a.b.y - if a.kind == Guard { 14. } else { 7. }
                    {
                        self.p.vy = -3.7;
                        self.score += 100;
                        if a.kind == Snow {
                            a.age = -1;
                        } else {
                            a.kind = Shell;
                            a.age = 0;
                            a.b.vx = 0.;
                        }
                        self.fx.push(Fx::Stomp);
                    } else if self.inv == 0 {
                        hurt = true
                    }
                }
                _ => {}
            }
        }

        for _ in 0..pickups {
            self.collect()
        }
        self.actors.retain(|a| {
            a.age >= 0
                && a.b.y < 260.
                && a.b.x >= (self.cam - 16) as f32
                && !(a.kind == Ball && a.b.x > (self.cam + 324) as f32)
        });
        if hurt {
            if self.size == 0 {
                self.die()
            } else {
                self.size = 0;
                self.inv = 110;
                self.fx.push(Fx::Shrink);
            }
        }
    }
}
