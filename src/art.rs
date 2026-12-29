use crate::game::*;
#[path = "finale.rs"]
mod finale;
#[path = "kremlin.rs"]
mod kremlin;
use crate::level::Tile;
use macroquad::prelude::Image;
const INK: u32 = 0x100e33;
const WHITE: u32 = 0xfffbea;
const GOLD: u32 = 0xffcc42;
const RED: u32 = 0xf53448;
const ICE: u32 = 0x87eaff;
const BLUE: u32 = 0x478ce2;
pub struct Screen(pub Image);
impl Screen {
    pub fn new() -> Self {
        Self(Image {
            width: 320,
            height: 240,
            bytes: vec![255; 320 * 240 * 4],
        })
    }
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let [_, r, g, b] = c.to_be_bytes();
        let l = x.max(0);
        let right = (x + w).min(320);
        if right <= l {
            return;
        }
        for j in y.max(0)..(y + h).min(240) {
            let i = ((j * 320 + l) * 4) as usize;
            for p in self.0.bytes[i..i + ((right - l) * 4) as usize].chunks_exact_mut(4) {
                p.copy_from_slice(&[r, g, b, 255])
            }
        }
    }
    fn star(&mut self, x: i32, y: i32, s: i32, c: u32) {
        self.r(x - s, y, s * 2 + 1, 1, c);
        self.r(x, y - s, 1, s * 2 + 1, c);
        if s > 2 {
            self.r(x - 1, y - 1, 3, 3, c)
        }
    }
    fn sprite(&mut self, x: i32, y: i32, flip: bool, s: &str, magic: bool) {
        for (j, row) in s.lines().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                let c = match ch {
                    'k' => INK,
                    'w' => WHITE,
                    's' => 0x9fdaff,
                    'r' => {
                        if magic {
                            0x00cadd
                        } else {
                            RED
                        }
                    }
                    'd' => {
                        if magic {
                            0x225cc3
                        } else {
                            0xa4123e
                        }
                    }
                    'o' => 0xffa36a,
                    'y' => GOLD,
                    'g' => 0x16bf81,
                    't' => 0x05656b,
                    'p' => 0x9f68dd,
                    _ => continue,
                };
                self.r(
                    x + if flip {
                        row.len() as i32 - 1 - i as i32
                    } else {
                        i as i32
                    },
                    y + j as i32,
                    1,
                    1,
                    c,
                )
            }
        }
    }
    fn glyph(ch: char) -> [u8; 7] {
        match ch {
            'А' | 'A' => [14, 17, 17, 31, 17, 17, 17],
            'Б' => [31, 16, 16, 30, 17, 17, 30],
            'В' => [30, 17, 17, 30, 17, 17, 30],
            'Г' => [31, 16, 16, 16, 16, 16, 16],
            'Д' => [7, 9, 9, 9, 9, 31, 17],
            'Е' | 'E' => [31, 16, 16, 30, 16, 16, 31],
            'Ж' => [21, 21, 21, 14, 21, 21, 21],
            'З' => [14, 17, 1, 6, 1, 17, 14],
            'N' => [17, 17, 25, 21, 19, 17, 17],
            'И' => [17, 17, 19, 21, 25, 17, 17],
            'Й' => [10, 4, 17, 19, 21, 25, 17],
            'К' => [17, 18, 20, 24, 20, 18, 17],
            'Л' => [7, 9, 9, 9, 9, 9, 17],
            'М' | 'M' => [17, 27, 21, 21, 17, 17, 17],
            'Н' => [17, 17, 17, 31, 17, 17, 17],
            'О' => [14, 17, 17, 17, 17, 17, 14],
            'П' => [31, 17, 17, 17, 17, 17, 17],
            'Р' | 'P' => [30, 17, 17, 30, 16, 16, 16],
            'С' => [15, 16, 16, 16, 16, 16, 15],
            'Т' | 'T' => [31, 4, 4, 4, 4, 4, 4],
            'У' => [17, 17, 17, 15, 1, 1, 14],
            'Ф' => [4, 14, 21, 21, 14, 4, 4],
            'Х' | 'X' => [17, 17, 10, 4, 10, 17, 17],
            'Ч' => [17, 17, 17, 15, 1, 1, 1],
            'Ш' => [21, 21, 21, 21, 21, 21, 31],
            'Ы' => [17, 17, 17, 29, 21, 21, 29],
            'Ь' => [16, 16, 16, 30, 17, 17, 30],
            'Я' => [15, 17, 17, 15, 5, 9, 17],
            '0' => [14, 17, 19, 21, 25, 17, 14],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 17, 14],
            '6' => [6, 8, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 2, 12],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            '!' => [4, 4, 4, 4, 4, 0, 4],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'Z' => [31, 1, 2, 4, 8, 16, 31],
            '<' => [2, 4, 8, 16, 8, 4, 2],
            '>' => [8, 4, 2, 1, 2, 4, 8],
            _ => [0; 7],
        }
    }
    fn label(&mut self, x: i32, y: i32, s: &str, z: i32, c: u32) {
        for (i, ch) in s.chars().enumerate() {
            for (j, bits) in Self::glyph(ch).iter().enumerate() {
                for k in 0..5 {
                    if bits & (16 >> k) != 0 {
                        self.r(x + (i as i32 * 6 + k) * z, y + j as i32 * z, z, z, c)
                    }
                }
            }
        }
    }
    fn center(&mut self, y: i32, s: &str, z: i32, c: u32) {
        let x = 160 - (s.chars().count() as i32 * 6 - 1) * z / 2;
        self.label(x + 1, y + z, s, z, INK);
        self.label(x, y, s, z, c)
    }
    fn fir(&mut self, x: i32, y: i32, n: i32, lit: bool, t: i32) {
        self.r(x - 3, y - 15, 6, 15, 0x392146);
        for i in (0..4).rev() {
            let top = y - n * (6 - i) - 4;
            for j in 0..n * 2 + i * 2 {
                let w = j * 3 / 4;
                self.r(x - w - 1, top + j, 2 * w + 3, 2, INK);
                self.r(x - w, top + j, 2 * w + 1, 1, 0x075066);
                self.r(x - w, top + j, w + 1, 1, 0x079083);
                if j < n + i * 2 + (w % 4) {
                    self.r(
                        x - w,
                        top + j,
                        2 * w + 1,
                        1,
                        if j < n / 2 + i * 2 { WHITE } else { ICE },
                    );
                }
            }
            if lit {
                for k in -1i32..=1 {
                    let a = x + k * (n + i) / 2;
                    let b = top + n + i * 2 + 3 - k.abs() * 2;
                    self.r(a - 2, b - 2, 5, 5, INK);
                    self.r(
                        a - 1,
                        b - 1,
                        3,
                        3,
                        [RED, GOLD, ICE][((i + k + 4 + t / 35) % 3) as usize],
                    );
                    self.r(a - 1, b - 1, 1, 1, WHITE)
                }
            }
        }
        if lit {
            self.star(x, y - n * 6 - 6, 5, GOLD);
            self.star(x, y - n * 6 - 6, 2, WHITE)
        }
    }
    fn cabin(&mut self, x: i32, y: i32, t: i32) {
        self.r(x - 26, y - 34, 52, 34, INK);
        for j in 0..8 {
            self.r(x - 24, y - 32 + j * 4, 48, 3, 0x964052)
        }
        for a in [x - 20, x + 9] {
            self.r(a - 2, y - 24, 15, 17, INK);
            self.r(a, y - 22, 11, 12, GOLD);
            self.r(a, y - 22, 11, 4, 0xff872b);
            self.r(a + 5, y - 22, 1, 12, 0x7a3047);
            self.r(a, y - 17, 11, 1, 0x7a3047);
            self.r(a - 2, y - 9, 15, 2, WHITE)
        }
        self.r(x - 6, y - 21, 12, 21, 0x411f48);
        self.r(x + 2, y - 10, 2, 2, GOLD);
        self.r(x + 12, y - 53, 9, 20, 0x733050);
        self.r(x + 11, y - 54, 11, 3, WHITE);
        for j in 0..22 {
            let w = j * 3 / 2;
            self.r(x - w - 2, y - 54 + j, w * 2 + 5, 5, INK);
            self.r(
                x - w,
                y - 54 + j,
                w * 2 + 1,
                3,
                if j > 18 { ICE } else { WHITE },
            );
        }
        for j in 0..11 {
            self.r(
                x - 30 + j * 6,
                y - 29,
                3,
                3,
                [RED, GOLD, ICE][((t / 24 + j) % 3) as usize],
            );
        }
    }
    fn scene(&mut self, cam: i32, t: i32, title: bool) {
        if !title {
            self.r(0, 0, 320, 240, 0x5276e7);
            for i in 0..3 {
                let x = (i * 148 + 98 - cam / 6).rem_euclid(448) - 42;
                let y = if i == 1 { 56 } else { 82 };
                for (dx, h, w) in [(0, 10, 43), (8, 15, 24), (15, 21, 12), (32, 14, 7)] {
                    for j in 0..h {
                        let inset = (4 - j).max(0);
                        self.r(
                            x + dx + inset,
                            y - h + j,
                            w - 2 * inset,
                            1,
                            if j < h - 4 { WHITE } else { 0xb1e8ff },
                        )
                    }
                }
            }
            for i in 0..4 {
                let a = (i * 147 + 140 - cam / 3).rem_euclid(580) - 60;
                for j in -47..=47 {
                    let y = if i % 2 == 0 { 168 } else { 188 } + j * j / 54;
                    if y < 208 {
                        self.r(a + j, y, 1, 208 - y, 0x78baff);
                        self.r(a + j, y, 1, 4, WHITE);
                    }
                }
                self.fir(a + 23, 208, if i % 2 == 0 { 8 } else { 5 }, i % 2 == 0, t);
            }
        } else {
            for (i, c) in [
                0x11134b, 0x171d62, 0x202a83, 0x29399c, 0x354db7, 0x505cca, 0x796bd2, 0xb67fce,
                0xffaec1,
            ]
            .iter()
            .enumerate()
            {
                self.r(0, i as i32 * 20, 320, 30, *c)
            }
            for i in 1..65 {
                self.star(
                    (i * 137 - cam / 10).rem_euclid(320),
                    i * i * 19 % 127,
                    if (i + t / 18) % 9 == 0 { 2 } else { 0 },
                    ICE,
                )
            }
            let moon = 293 - cam / 24;
            for j in -17i32..=17 {
                let w = ((300 - j * j) as f32).sqrt() as i32;
                self.r(moon - w, 50 + j, w * 2, 1, 0xfff5bc)
            }
            for j in 0..3 {
                self.r(moon - 10 + j * 5, 55 + j * 3, 5, 3, 0xffda9b)
            }
            for i in 0..10 {
                let a = (i * 97 - cam / 6).rem_euclid(440) - 60;
                let y = 111 + i * 37 % 47;
                for j in 0..58 {
                    self.r(a - j, y + j, 2 * j + 1, 1, 0x5355b1);
                    self.r(a - j, y + j, j, 1, 0x7787e3);
                    if j < 14 + j % 4 {
                        self.r(a - j, y + j, 2 * j + 1, 1, 0xb1daff)
                    }
                }
            }
            self.r(0, 168, 320, 42, 0x344896);
            for i in 0..33 {
                let x = (i * 11 - cam / 4).rem_euclid(363) - 20;
                let h = 18 + i * 19 % 33;
                for j in 0..h {
                    self.r(x - j / 4, 186 - h + j, 1 + j / 4 * 2, 1, 0x25357d)
                }
            }
            for x in 0..320 {
                let j = (x + cam / 3) % 144 - 72;
                let y = 178 + j * j / 340;
                self.r(x, y, 1, 35, 0x85baff);
                self.r(x, y, 1, 3, 0xd0faff)
            }
            let base = -(cam / 2 % 400);
            for x in [base, base + 400] {
                self.fir(x + 12, 206, 10, true, t);
                self.fir(x + 96, 205, 5, false, t);
                self.cabin(x + 236, 203, t);
                self.fir(x + 284, 206, 14, true, t);
                self.fir(x + 330, 206, 8, false, t);
            }
        }
        for i in 1..if title { 85 } else { 36 } {
            let a = (i * 137 + i * i * 11 - cam / 2 + (t / 8 + i * 7) % 23).rem_euclid(320);
            let b = (i * 67 + t / (2 + i % 4)) % 210;
            self.r(
                a,
                b,
                1 + i % 2,
                1 + i % 2,
                if i % 3 == 0 { WHITE } else { ICE },
            )
        }
    }

    fn toy(&mut self, x: i32, y: i32, t: i32) {
        self.r(x - 2, y - 7, 5, 3, GOLD);
        for j in -5i32..=5 {
            let w = 5 - (j.abs() - 2).max(0);
            self.r(x - w - 1, y + j, 2 * w + 3, 2, INK);
            self.r(
                x - w,
                y + j,
                w * 2 + 1,
                1,
                if j.abs() < 1 {
                    GOLD
                } else if j > 2 {
                    0xa3195d
                } else {
                    RED
                },
            );
        }
        self.r(x - 3, y - 3, 3, 2, WHITE);
        if t % 65 < 15 {
            self.star(x + 3, y - 4, 2, WHITE)
        }
    }
    fn tile(&mut self, x: i32, y: i32, c: Tile, t: i32) {
        use Tile::*;
        match c {
            Empty | Hidden1Up => return,
            FlagPole => {
                self.r(x, y, 3, 16, WHITE);
                return;
            }
            FlagTop => {
                self.r(x, y + 8, 3, 8, WHITE);
                self.star(x + 1, y + 8, 6, GOLD);
                for i in 0..27 {
                    let flutter = if i > 10 {
                        ((i + t / 3) % 12 - 6).abs() / 3
                    } else {
                        0
                    };
                    let top = y + 14 + flutter;
                    self.r(x + 3 + i, top, 1, 6, 0xffffff);
                    self.r(x + 3 + i, top + 6, 1, 6, 0x0039a6);
                    self.r(x + 3 + i, top + 12, 1, 6, 0xd52b1e);
                }
                return;
            }
            SidePipe => {
                self.r(x, y, 16, 16, INK);
                self.r(x, y + 1, 16, 14, 0x19aa42);
                self.r(x, y + 3, 16, 4, 0x9ef23a);
                self.r(x, y + 12, 16, 3, 0x036534);
                return;
            }
            CastleDoor | CastleWall => return,
            _ => {}
        }
        if !matches!(c, PipeBodyLeft | PipeBodyRight) {
            self.r(x, y, 16, 16, INK);
        }
        match c {
            PipeTopLeft | PipeTopRight | PipeBodyLeft | PipeBodyRight => {
                let rim = matches!(c, PipeTopLeft | PipeTopRight);
                let right = matches!(c, PipeTopRight | PipeBodyRight);
                let inset = if rim { 1 } else { 3 };
                let start = if right { 0 } else { inset };
                let width = 16 - inset;
                let top = if rim { 1 } else { 0 };
                let h = if rim { 14 } else { 16 };
                self.r(x + if right { 0 } else { start - 1 }, y, width + 1, 16, INK);
                self.r(x + start, y + top, width, h, 0x18ac40);
                if right {
                    self.r(x + width - 7, y + top, 5, h, 0x036534);
                    self.r(x + width - 1, y + top, 1, h, 0x91e648);
                    for j in (top..top + h).step_by(2) {
                        self.r(x + width - 8, y + j, 1, 1, 0x036534)
                    }
                } else {
                    self.r(x + start + 2, y + top, 5, h, 0x9ef23a);
                    self.r(x + start + 8, y + top, 1, h, 0x9ef23a);
                    self.r(x + start + 3, y + top, 1, h, 0xebffac);
                }
                if rim {
                    self.r(x + start, y + 13, width, 2, 0x025136);
                    self.r(x + start, y + 1, width, 2, WHITE);
                    self.r(x + start + 2, y + 3, 3, 2, ICE);
                }
            }
            Ground => {
                self.r(x, y, 15, 15, 0xbb4d26);
                self.r(x, y, 15, 1, 0xffbb77);
                self.r(x, y, 1, 14, 0xffbb77);
                self.r(x + 10, y, 1, 9, INK);
                self.r(x + 10, y + 8, 6, 1, INK);
                self.r(x, y + 11, 7, 1, INK);
                self.r(x + 6, y + 12, 1, 4, INK);
                self.r(x + 7, y + 10, 2, 1, INK);
                self.r(x + 9, y + 9, 1, 1, INK);
                self.r(x + 11, y + 1, 1, 6, 0xffbf83);
                self.r(x + 7, y + 12, 1, 3, 0xffbc76);
                if y == 208 {
                    self.r(x, y, 16, 2, WHITE);
                    self.r(x + 3, y + 2, 5, 1, ICE);
                    self.r(x + 5, y + 3, 2, 2, ICE);
                }
            }
            HardBlock => {
                self.r(x + 1, y + 1, 14, 14, BLUE);
                self.r(x + 1, y + 1, 12, 12, ICE);
                self.r(x + 1, y + 1, 14, 2, WHITE);
                for j in 0..6 {
                    self.r(x + 3 + j, y + 10 - j, 2, 2, WHITE)
                }
            }
            Brick | MultiCoinBrick(_) | StarBrick => {
                for j in 0..3 {
                    let a = if j == 1 { 5 } else { 10 };
                    for (l, w) in [(0, a), (a, 16 - a)] {
                        self.r(x + l, y + 5 * j, w - 1, 4, 0xc24a20);
                        self.r(x + l, y + j * 5, w - 1, 1, 0xffb878)
                    }
                }
            }
            Used => {
                self.r(x + 1, y + 1, 14, 14, 0x714666);
                self.r(x + 3, y + 3, 10, 10, 0x532d55);
            }
            _ => {
                self.r(x + 1, y + 1, 14, 14, 0xc84824);
                self.r(
                    x + 1,
                    y + 1,
                    13,
                    12,
                    if t % 70 < 48 { GOLD } else { 0xffae2d },
                );
                self.r(x + 1, y + 1, 13, 1, WHITE);
                for (j, v) in [14, 17, 17, 2, 4, 4, 0, 4].iter().enumerate() {
                    for k in 0..5 {
                        if v & (16 >> k) != 0 {
                            self.r(x + 3 + k * 2, y + 3 + j as i32, 2, 1, 0x76253e)
                        }
                    }
                }
            }
        }
    }
    fn santa(&mut self, g: &Game) {
        let x = g.p.x.round() as i32 - g.cam - 8;
        let y = g.p.y.round() as i32;
        let f = g.facing < 0;
        let magic = (g.size == 2) ^ (g.star > 0 && g.tick % 8 < 4);
        let tall = g.height() > 15 || g.mode == Mode::Title;
        let b = if tall { y - 30 } else { y - 18 };
        let walk = if g.mode == Mode::Finish && g.finish_frame <= SLIDE_END {
            (g.tick / 6) % 2
        } else if !g.p.ground {
            2
        } else if g.p.vx.abs() > 0.12 {
            (g.tick / 6) % 3
        } else {
            0
        };
        for a in [3, 10] {
            let dx = if walk == 2 {
                if a == 3 { -2 } else { 2 }
            } else {
                0
            };
            self.r(
                x + a + dx,
                y - 5,
                5,
                if walk == 1 && a == 3 { 3 } else { 5 },
                INK,
            )
        }
        if tall {
            self.sprite(
                x,
                y - 19,
                f,
                "...kkkkkkkkkk...
..kddrrrrrrrrk..
.kddrrrrwrrrrrk.
.kdrdrrrwrrrdrk.
.kwskrrrwrrrkwk.
.kddkkkkkyykkdk.
.kkkdrkkyyykkk..
..kddrrrwrrrrk..
..kddrrrwrrrrk..
.kddrrrrwrrrrrk.
.kddrrrrwrrrrrk.
.ksssswwwwwwwsk.
.kwwwwwwwwwwwwk.
..kkkkkkkkkkkk..",
                magic,
            )
        } else {
            self.r(x + 2, y - 9, 13, 7, INK);
            self.r(x + 3, y - 8, 11, 5, if magic { BLUE } else { RED });
            self.r(x + 4, y - 4, 9, 1, WHITE)
        }
        self.sprite(
            x,
            b,
            f,
            "......kkkkk.....
....kkrrrrrkk...
...kddrrrrrrrk..
..kddrrrrrrrrk..
.kwwkwwwwwwwwwk.
.kssksssssssssk.
..kkkwwookoook..
...kwswookoook..
...kwwwoooorrrk.
...kswwwwwwwwwk.
..krkswwkkwwwk..
..kdkkswwwwwsk..
..kwskkswwwsk...
...kk..ksssk....
........kkk.....",
            magic,
        );
        if g.throw > 3 {
            self.r(x + if f { -3 } else { 13 }, b + 10, 6, 4, RED)
        }
    }
    pub fn paint(&mut self, g: &Game, t: i32) {
        let cam = g.cam;
        if g.underground() {
            self.r(0, 0, 320, 240, 0x0d1031);
        } else {
            self.scene(cam, t, g.mode == Mode::Title);
        }
        if g.finish_frame > 0 {
            self.dusk(g.finish_frame);
            self.fireworks(g.finish_frame);
        }
        if g.passage.is_some() {
            self.santa(g)
        }
        for a in &g.actors {
            if g.mode == Mode::Title {
                break;
            }
            let x = a.b.x.round() as i32 - cam;
            let y = a.b.y.round() as i32;
            if !(-18..338).contains(&x) {
                continue;
            }
            match a.kind {
                Kind::Life => {
                    self.r(x - 6, y - 12, 12, 12, INK);
                    self.r(x - 5, y - 11, 10, 10, 0x08ce73);
                    self.r(x - 1, y - 14, 2, 13, WHITE);
                    self.r(x - 6, y - 9, 12, 2, WHITE);
                    self.r(x - 4, y - 14, 8, 2, GOLD);
                }
                Kind::Star => {
                    self.star(x, y - 7, 7, GOLD);
                    self.star(x, y - 7, 3, WHITE);
                }
                Kind::Pop | Kind::Ornament => self.toy(x, y - 6, t + x),
                Kind::Ball => {
                    self.toy(x, y - 4, t);
                    self.star(x - 6 * a.b.vx.signum() as i32, y - 4, 2, GOLD)
                }
                Kind::Shard => self.r(x, y, 5, 5, RED),
                Kind::Shell => {
                    self.sprite(
                        x - 8,
                        y - 13,
                        false,
                        ".....kkkkkk.....
...kkggggggkk...
..kgggttttgggk..
.kggttggggttggk.
.kgtggggggggtgk.
.ktgggtggtgggtk.
.ktggggttggggtk.
.kgggttggttgggk.
.kggttggggttggk.
.kttggggggggttk.
.kssssssssssssk.
..kkkkkkkkkkkk..
................",
                        false,
                    );
                }
                Kind::Guard => {
                    self.sprite(
                        x - 8,
                        y - 24,
                        false,
                        ".....kkkkkk.....
....krrrrrrk....
...krrrwwrrrk...
..krrrrrrrrrrk..
..kwwwwwwwwwwk..
..kssssssssssk..
..kwwwwwwwwwsk..
..kwkkwwwkkwsk..
..kwwkwwwkwwsk..
..koooowwwwwsk..
...krrrrrrrrk...
..kwwwwwwrrwsk..
.kwwwwkkwrrwssk.
.kwwwwwwwrrwssk.
.ksswwkkwwwsssk.
..kssssssssssk..
..kggggggggggk..
.kgggttggttgggk.
.kggtggttggtggk.
.kttgggttgggttk.
.ktggggggggggtk.
.kssssssssssssk.
..kkkkkkkkkkkk..
..kkk......kkk..",
                        false,
                    );
                }
                Kind::Snow => {
                    self.sprite(
                        x - 8,
                        y - 16,
                        false,
                        ".....kkkkkk.....
....kppppppk....
...kppppppppk...
..kkkkkkkkkkkk..
..kwwwwwwwwwsk..
..kwkkwwwkkwsk..
..kwwkwwwkwwsk..
..koooowwwwwsk..
...krrrrrrrrk...
..kwwwwwwrrwsk..
.kwwwwkkwrrwssk.
.kwwwwwwwrrwssk.
.ksswwkkwwwsssk.
..kssssssssssk..
...kkkkkkkkkk...",
                        false,
                    );
                    self.r(x - 7 + (t / 9) % 2 * 3, y - 2, 10, 2, INK)
                }
                Kind::Tree | Kind::Magic => {
                    for j in 0..12 {
                        let w = 1 + j / 2 + j % 4 / 2;
                        self.r(x - w - 1, y - 15 + j, 2 * w + 3, 2, INK);
                        self.r(
                            x - w,
                            y - 15 + j,
                            2 * w + 1,
                            1,
                            if a.kind == Kind::Magic { ICE } else { 0x1ce457 },
                        )
                    }
                    self.r(x - 2, y - 3, 5, 3, 0x953141);
                    if a.kind == Kind::Magic {
                        self.star(x, y - 15, 3, GOLD);
                        for i in 0..3 {
                            self.r(x - 2 + i * 2, y - 8 + i % 2 * 2, 2, 2, RED)
                        }
                    }
                }
            }
        }
        for (&(x, y), &tile) in g.map.range((cam / 16, 0)..=(cam / 16 + 20, 15)) {
            if g.mode == Mode::Title && y < 13 {
                continue;
            }
            let shift = match g.bump {
                Some((a, b, n)) if a == x && b == y => n.min(10 - n),
                _ => 0,
            };
            let px = if matches!(tile, Tile::FlagPole | Tile::FlagTop) {
                crate::level::FLAG - cam
            } else {
                x * 16 - cam
            };
            let py = y * 16 - shift;
            self.tile(px, py, tile, t);
            if g.underground() && matches!(tile, Tile::Brick | Tile::Ground) {
                for j in py..py + 16 {
                    let start = ((j * 320 + px) * 4) as usize;
                    for pixel in self.0.bytes[start..start + 64].chunks_exact_mut(4) {
                        if pixel[0] > 140 && pixel[2] < 150 {
                            pixel.swap(0, 2);
                        }
                    }
                }
            }
        }
        self.kremlin(g, t);
        if g.underground() {
            let x = crate::level::SIDE_PIPE - cam;
            self.r(x, 176, 34, 32, INK);
            self.r(x + 1, 178, 33, 28, 0x19aa42);
            self.r(x + 1, 181, 33, 6, 0x9ef23a);
            self.r(x + 1, 198, 33, 5, 0x036534);
            self.r(x + 13, 176, 2, 32, INK);
            self.r(x - 26, 183, 18, 18, INK);
            self.r(x - 23, 191, 10, 3, GOLD);
            for i in 0..5 {
                self.r(x - 16 + i, 188 + i, 1, 9 - 2 * i, GOLD);
            }
        }
        if g.finish_frame < INSIDE
            && g.passage.is_none()
            && g.mode != Mode::Title
            && (g.inv % 6 < 3 || g.mode == Mode::Dead)
        {
            self.santa(g);
            if g.mode == Mode::Finish && g.finish_frame <= SLIDE_END {
                let x = crate::level::FLAG - cam;
                let y = g.p.y as i32 - g.height() + 5;
                self.r(x - 3, y, 7, 5, INK);
                self.r(x - 2, y + 1, 5, 3, RED);
            }
        }
        if g.mode != Mode::Title && cam + 320 > crate::level::DOOR - 8 {
            self.door(g)
        }
        if g.mode == Mode::Title {
            let mut hero = Self::new();
            hero.santa(g);
            for j in 0..30 {
                for i in 0..16 {
                    let idx = ((178 + j) * 320 + 32 + i) * 4;
                    let c = u32::from_be_bytes([
                        0,
                        hero.0.bytes[idx],
                        hero.0.bytes[idx + 1],
                        hero.0.bytes[idx + 2],
                    ]);
                    if c != 0xffffff {
                        self.r(136 + 3 * i as i32, 83 + 3 * j as i32, 3, 3, c)
                    }
                }
            }
            for d in [-1, 1] {
                for i in 0..3 {
                    self.toy(
                        160 + d * (47 + i * 19),
                        101 + i * 9 + (t / 14 + i) % 3,
                        t + 13 * i,
                    )
                }
            }
            self.center(19, "НОВОГОДНИЙ ЗАБЕГ", 1, WHITE);
            for (dy, col) in [(5, INK), (3, 0x9e2746), (0, GOLD)] {
                self.label(55, 39 + dy, "ДЕД МОРОЗ", 4, col)
            }
            for i in [55, 79, 103, 151, 175, 199, 223, 247] {
                self.r(i + 4, 37, 12, 3, WHITE);
                self.r(i + 6, 40, 3, 2, WHITE)
            }
            self.r(92, 181, 136, 20, INK);
            self.r(93, 182, 134, 1, ICE);
            self.center(188, "ENTER - ИГРАТЬ", 1, WHITE);
            if t % 70 < 50 {
                self.label(101, 188, ">", 1, GOLD);
                self.label(213, 188, "<", 1, GOLD)
            }
            self.r(0, 221, 320, 19, INK);
            self.center(
                227,
                "< > ХОД   Z ПРЫЖОК   X БЕГ И БРОСОК   P ПАУЗА",
                1,
                WHITE,
            );
            return;
        }
        if g.underground() {
            self.r(0, 0, 320, 30, INK);
        }
        for (x, name, num) in [
            (12, "МОРОЗ", format!("{:06}", g.score)),
            (91, "ИГРУШКИ", format!("  X{:02}", g.toys)),
            (162, "ЖИЗНИ", format!("  {}", g.lives)),
            (215, "ТУР", "1-1".into()),
            (269, "ВРЕМЯ", format!("{:03}", (g.time + 59) / 60)),
        ] {
            self.label(x, 7, name, 1, ICE);
            self.label(x, 17, &num, 1, WHITE)
        }
        self.toy(96, 21, t);
        let msg = match g.mode {
            Mode::Win => {
                self.r(6, 42, 184, 90, INK);
                for y in [44, 129] {
                    self.r(8, y, 180, 1, ICE);
                }
                self.label(15, 53, "С НОВЫМ ГОДОМ!", 2, WHITE);
                self.label(53, 79, "2027", 4, 0xb44325);
                self.label(52, 76, "2027", 4, GOLD);
                for x in [29, 167] {
                    self.star(x, 90, 6, ICE);
                    self.star(x, 90, 2, WHITE);
                }
                self.label(57, 115, "ENTER - ЗАНОВО", 1, WHITE);
                return;
            }
            Mode::Over => "ИГРА ОКОНЧЕНА",
            Mode::Pause => "ПАУЗА",
            _ => return,
        };
        self.r(53, 77, 214, 61, INK);
        self.r(55, 79, 210, 1, ICE);
        self.r(55, 135, 210, 1, ICE);
        self.center(90, msg, 2, GOLD);
        self.center(
            115,
            if g.mode == Mode::Pause {
                "P - ПРОДОЛЖИТЬ"
            } else {
                "ENTER - ЗАНОВО"
            },
            1,
            WHITE,
        );
    }
}
