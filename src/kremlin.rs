//! Пиксельный фасад у финиша. Все размеры заданы в пикселях игрового экрана.
use super::*;

const BRICK: u32 = 0xbf392d;
const SHADE: u32 = 0x7e2032;
const STONE: u32 = 0xffdeaf;

impl Screen {
    fn masonry(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.r(x - 1, y - 1, w + 2, h + 1, INK);
        self.r(x, y, w, h, BRICK);
        for row in 0..h / 4 {
            for col in 0..w / 8 {
                let dx = x + col * 8 + (row % 2) * 3;
                if dx + 5 <= x + w {
                    self.r(
                        dx,
                        y + row * 4 + 1,
                        5,
                        1,
                        if (row + col) % 3 == 0 {
                            0xdf5033
                        } else {
                            0xa2302d
                        },
                    );
                }
            }
        }
        self.r(x, y, 2, h, 0xef6439);
        self.r(x + w - 4, y, 4, h, SHADE);
    }

    fn cornice(&mut self, x: i32, y: i32, r: i32) {
        self.r(x - r - 1, y - 1, 2 * r + 3, 6, INK);
        self.r(x - r, y, 2 * r + 1, 4, 0xc48363);
        self.r(x - r, y, 2 * r + 1, 2, WHITE);
        for a in (-r + 1..r).step_by(4) {
            self.r(x + a, y + 2, 2, 2, STONE)
        }
    }

    fn roof(&mut self, x: i32, base: i32, r: i32, h: i32) {
        for j in 0..h {
            let w = (j * r) / (h - 1);
            let y = base - h + j;
            self.r(x - w - 1, y, 2 * w + 3, 1, INK);
            self.r(x - w, y, w * 2 + 1, 1, 0x054352);
            self.r(x - w, y, w + 1, 1, 0x078675);
            if j % 5 == 0 {
                self.r(x - w, y, 2 * w + 1, 1, 0x065c58)
            }
            for dx in [-w / 2, w / 2] {
                self.r(x + dx, y, 1, 1, 0x39b48c)
            }
            self.r(x - w, y, 1, 1, ICE);
        }
        self.r(x, base - h - 5, 1, 6, GOLD);
        self.r(x - 1, base - h - 4, 3, 3, GOLD);
        self.cornice(x, base, r);
    }

    fn arch(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for j in 0..w {
            let half = (((w * w - (w - j) * (w - j)) as f32).sqrt()) as i32;
            self.r(x - half, y + j, 2 * half + 1, 1, color);
        }
        self.r(x - w, y + w, 2 * w + 1, h - w, color);
    }

    fn chimes(&mut self, x: i32, y: i32, midnight: bool) {
        for (r, c) in [(15, INK), (14, GOLD), (13, 0x9d5525), (12, INK)] {
            for dy in -r..=r {
                let w = ((r * r - dy * dy) as f32).sqrt() as i32;
                self.r(x - w, y + dy, 2 * w + 1, 1, c);
            }
        }
        for i in 0..12 {
            let angle = i as f32 * std::f32::consts::TAU / 12.;
            for r in 9..=11 {
                self.r(
                    x + (angle.sin() * r as f32).round() as i32,
                    y - (angle.cos() * r as f32).round() as i32,
                    1,
                    1,
                    GOLD,
                );
            }
        }
        self.r(x, y - 7, 1, 8, WHITE);
        if midnight {
            self.r(x - 1, y - 6, 2, 6, GOLD)
        } else {
            for i in 0..9 {
                self.r(x - i / 2, y - i, 1, 2, GOLD)
            }
        }
        self.r(x - 1, y - 1, 3, 3, GOLD);
    }

    pub(super) fn kremlin(&mut self, g: &Game, t: i32) {
        let x = crate::level::DOOR - g.cam;
        if !(-90..410).contains(&x) {
            return;
        }
        let light = if g.finish_frame >= INSIDE {
            GOLD
        } else {
            0xff9540
        };
        // Боковые башни и стена с двурогими зубцами.
        for side in [-1, 1] {
            let a = x + side * 70;
            self.masonry(a - 11, 145, 23, 63);
            self.masonry(a - 8, 134, 17, 13);
            for dx in [-4, 0, 4] {
                self.arch(a + dx, 136, 1, 7, INK)
            }
            self.roof(a, 132, 10, 23);
            self.cornice(a, 146, 12);
            self.arch(a, 154, 3, 10, STONE);
            self.arch(a, 155, 2, 9, INK);
            self.r(a, 157, 1, 6, light);
        }
        self.masonry(x - 84, 175, 169, 33);
        for i in -8..=8 {
            let a = x + i * 10;
            self.r(a - 4, 167, 9, 9, INK);
            self.r(a - 3, 168, 7, 9, BRICK);
            for j in 0..4 {
                self.r(a - 3 + j, 167 + j, 7 - j * 2, 1, INK);
                self.r(a - 3 + j, 166 + j, 1, 2, WHITE);
                self.r(a + 3 - j, 166 + j, 1, 2, WHITE);
            }
            self.r(a, 171, 1, 3, SHADE);
            self.arch(a, 187, 2, 9, SHADE);
            self.r(a, 190, 1, 5, INK);
        }
        self.r(x - 84, 179, 169, 2, 0xf58358);
        self.r(x - 84, 181, 169, 2, SHADE);
        self.r(x - 84, 204, 169, 4, STONE);

        // Ворота, белокаменное обрамление и ярус курантов.
        self.masonry(x - 24, 150, 49, 58);
        self.arch(x, 162, 14, 46, STONE);
        self.arch(x, 165, 12, 43, SHADE);
        self.arch(x, 167, 10, 41, INK);
        self.r(x - 2, 161, 5, 6, WHITE);
        for side in [-1, 1] {
            self.r(x + side * 21 - 1, 152, 3, 56, STONE);
            self.arch(x + side * 17, 164, 2, 12, INK);
            self.r(x + side * 17, 166, 1, 9, light);
            self.r(x + side * 19 - 4, 202, 9, 6, STONE);
        }
        self.cornice(x, 150, 26);
        self.masonry(x - 18, 109, 37, 41);
        for dx in [-17, 16] {
            self.r(x + dx, 110, 2, 40, STONE)
        }
        self.chimes(x, 129, g.finish_frame >= INSIDE);
        self.cornice(x, 108, 20);
        // Открытая звонница, малые шпили и зелёный шатёр.
        self.masonry(x - 12, 88, 25, 20);
        for dx in [-8, 0, 8] {
            self.arch(x + dx, 92, 3, 14, STONE);
            self.arch(x + dx, 94, 2, 12, INK);
            self.r(x + dx - 1, 99, 3, 4, light);
        }
        for dx in [-17, 17] {
            self.r(x + dx - 2, 99, 5, 9, STONE);
            self.roof(x + dx, 98, 3, 9);
        }
        self.roof(x, 87, 14, 36);
        self.sprite(
            x - 7,
            33,
            false,
            ".......y.......
.......y.......
......yry......
......yry......
.....yrrry.....
yyyyyrrrrryyyyy
.yrrrrrrrrrrry.
..yrrrrodddyy..
...yrrrdddy....
....yrrdddy....
...yrrrydddy...
...yryy.yydy...
..yy.......yy..",
            false,
        );
        if t % 100 < 12 {
            self.star(x - 2, 39, 2, WHITE)
        }
    }
}
