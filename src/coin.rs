use rodio::Source;
use std::time::Duration;

pub struct CoinGrabSfx {
    sample_rate: u32,
    current_sample: usize,
    total_samples: usize,
}

impl CoinGrabSfx {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            current_sample: 0,
            total_samples: (sample_rate as f32 * 0.38) as usize,
        }
    }
}

impl Iterator for CoinGrabSfx {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.current_sample >= self.total_samples {
            return None;
        }
        let t = self.current_sample as f32 / self.sample_rate as f32;
        self.current_sample += 1;

        // Переключение с B5 на E6 через 70 мс.
        let freq = if t < 0.07 { 987.77 } else { 1318.51 };
        let phase = (t * freq) % 1.0;
        let wave = if phase < 0.5 { 1.0 } else { -1.0 };
        let envelope = if t < 0.07 {
            0.25
        } else {
            let decay = 1.0 - ((t - 0.07) / (0.38 - 0.07));
            0.25 * decay.max(0.0)
        };
        Some(wave * envelope)
    }
}

impl Source for CoinGrabSfx {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_millis(380))
    }
}

#[test]
fn coin_sound() {
    let clip = CoinGrabSfx::new(crate::chip::RATE as u32);
    let samples: Vec<_> = clip.collect();
    assert_eq!(samples.len(), 16758);
    assert!(samples[..3087].iter().all(|v| v.abs() == 0.25));
    assert!(samples[3087..].windows(2).all(|s| s[0].abs() > s[1].abs()));
    assert!(samples.last().unwrap().abs() < 0.00002);
    crate::chip::save_wav("target/coin.wav", &samples);
}
