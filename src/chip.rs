//! Общие генераторы звука для партитуры и эффектов.
pub const RATE: usize = 44_100;

pub fn pulse(phase: f32, duty: f32) -> f32 {
    // Убираем постоянную составляющую при несимметричной скважности.
    if phase < duty {
        2.0 * (1.0 - duty)
    } else {
        -2.0 * duty
    }
}

pub fn triangle(phase: f32) -> f32 {
    let step = (phase * 32.) as i32;
    (if step < 16 { 15 - step } else { step - 16 }) as f32 / 7.5 - 1.
}

pub struct Noise(u16);
impl Noise {
    pub fn new() -> Self {
        Self(1)
    }
    pub fn advance(&mut self) {
        let bit = (self.0 ^ (self.0 >> 1)) & 1;
        self.0 = (self.0 >> 1) | (bit << 14);
    }
    pub fn level(&self) -> f32 {
        if self.0 & 1 == 0 { 1. } else { -1. }
    }
}

// Время атаки и отпускания задано в сэмплах. Края ноты всегда нулевые.
pub fn envelope(age: usize, len: usize, attack: usize, release: usize) -> f32 {
    let rise = age as f32 / attack.max(1) as f32;
    let fall = len.saturating_sub(age + 1) as f32 / release.max(1) as f32;
    rise.min(fall).min(1.)
}

#[cfg(test)]
pub fn save_wav(path: &str, samples: &[f32]) {
    let size = samples.len() as u32 * 2;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend((RATE as u32).to_le_bytes());
    wav.extend((RATE as u32 * 2).to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(size.to_le_bytes());
    for &s in samples {
        wav.extend(((s * 32767.) as i16).to_le_bytes());
    }
    std::fs::write(path, wav).unwrap();
}
