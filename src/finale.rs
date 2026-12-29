use super::*;
impl Screen {
    pub(super) fn dusk(&mut self, frame: i32) {
        let fade = (frame - LAND).clamp(0, 72) as u32;
        if fade == 0 {
            return;
        }
        for (i, p) in self.0.bytes.chunks_exact_mut(4).enumerate() {
            let y = (i / 320) as u32;
            let night = if p[..3] == [82, 118, 231] {
                [10 + y / 7, 12 + y / 9, 51 + y / 3]
            } else {
                [p[0] as u32 / 4, p[1] as u32 / 4, p[2] as u32 / 3 + 26]
            };
            for c in 0..3 {
                p[c] = ((p[c] as u32 * (72 - fade) + night[c] * fade) / 72) as u8;
            }
        }
        for i in 0..(fade as i32) {
            let x = (i * 193 + 27) % 320;
            let y = 32 + (i * i * 13 + 17 * i) % 110;
            self.star(x, y, if (frame / 8 + i) % 21 == 0 { 1 } else { 0 }, ICE)
        }
    }
    pub(super) fn fireworks(&mut self, frame: i32) {
        for (n, (at, x, y)) in BURSTS.into_iter().enumerate() {
            let age = frame - at;
            let color = [0xff5673, ICE, GOLD, 0x68ffad, 0xff83e8, GOLD][n];
            if (-24..0).contains(&age) {
                let height = y + (175 - y) * age * age / 576;
                for j in 1..6 {
                    self.r(x + j % 2, height + j * 2, 1, 1, GOLD)
                }
                self.star(x, height, 2, WHITE);
            }
            if !(0..54).contains(&age) {
                continue;
            }
            if age < 6 {
                self.star(x, y, 10 - age, WHITE)
            }
            // Радиальная скорость убывает, искры постепенно опускаются.
            for i in 0..36 {
                let angle = (i as f32 + n as f32 * 0.31) * std::f32::consts::TAU / 36.;
                let (sin, cos) = angle.sin_cos();
                let speed = if i % 2 == 0 { 2.82 } else { 1.77 };
                for trail in (0..=3).rev() {
                    let a = age - trail;
                    if a < 0 || a > 40 + (i * 7) % 14 || a > 28 && (i + a) % 4 == 0 {
                        continue;
                    }
                    let u = a as f32;
                    let r = speed * u / (1. + 0.029 * u);
                    let px = x + (r * cos).round() as i32;
                    let py = y + (r * sin + 0.011 * u * u).round() as i32;
                    let ink = if trail > 1 {
                        (color >> 1) & 0x7f7f7f
                    } else if age < 9 || (i + age) % 9 == 0 {
                        WHITE
                    } else {
                        color
                    };
                    if trail == 0 && age < 30 && i % 3 == 0 {
                        self.star(px, py, if i % 6 == 0 { 2 } else { 1 }, ink)
                    } else {
                        let size = if age < 32 && trail == 0 { 2 } else { 1 };
                        self.r(px, py, size, size, ink)
                    }
                }
            }
        }
    }
    pub(super) fn door(&mut self, g: &Game) {
        let x = crate::level::DOOR - g.cam - 8;
        let width = if g.finish_frame < AT_DOOR {
            (AT_DOOR - 10 - g.finish_frame).clamp(0, 16) / 2
        } else {
            ((g.finish_frame - AT_DOOR) * 8 / (INSIDE - AT_DOOR)).min(8)
        };
        for left in [x, x + 16 - width] {
            self.r(left, 176, width, 32, 0x522040);
            if width > 1 {
                self.r(left + 1, 177, width - 1, 30, 0x933849);
            }
        }
        if width >= 5 {
            self.r(x + width - 3, 192, 2, 2, GOLD);
            self.r(x + 17 - width, 192, 2, 2, GOLD);
        }
        if g.finish_frame >= INSIDE {
            self.r(x + 1, 206, 14, 2, GOLD);
        }
    }
}
