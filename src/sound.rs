use crate::chip::{self, Noise, RATE};
use crate::jump;
use rodio::{Decoder, OutputStream, Sink, Source, buffer::SamplesBuffer};
use std::{sync::mpsc, thread};
#[derive(Clone, Copy)]
pub enum Fx {
    Jump,
    Toy,
    Bump,
    Break,
    Stomp,
    Reveal,
    Grow,
    Shot,
    Shrink,
    Death,
    Flagpole,
    Complete,
    Firework,
}

const JUMP_GAIN: f32 = 0.55;
const FRAME: usize = RATE / 60;

// Each entry holds the oscillator frequency for one video frame.
impl Fx {
    fn voice(self) -> (&'static [u16], f32, f32, f32) {
        use Fx::*;
        // Pitch, pulse duty, triangle level, noise level.
        match self {
            Jump => unreachable!("Прыжок воспроизводится из записи"),
            Toy => unreachable!("Для игрушек используется CoinGrabSfx"),
            Bump => (&[186, 151, 114, 83, 62, 49], 0.5, 0.9, 0.17),
            Break => (
                &[
                    277, 184, 100, 62, 231, 141, 73, 55, 162, 116, 69, 47, 145, 84, 51, 39,
                ],
                0.125,
                0.45,
                0.92,
            ),
            Stomp => (&[611, 408, 265, 180, 125, 86, 71], 0.25, 0.56, 0.14),
            Reveal => (
                &[
                    265, 339, 446, 566, 343, 452, 575, 718, 459, 584, 732, 901, 597, 745, 918, 1104,
                ],
                0.125,
                0.14,
                0.,
            ),
            Grow => (
                &[
                    338, 338, 467, 467, 615, 615, 442, 442, 584, 584, 784, 784, 548, 548, 747, 747,
                    995, 995, 761, 761, 1006, 1006, 1356, 1356, 1356, 1356,
                ],
                0.25,
                0.3,
                0.,
            ),
            Shot => (&[526, 704, 474, 321, 221, 159, 121, 108], 0.5, 0.56, 0.),
            Shrink => (
                &[
                    897, 715, 558, 427, 766, 586, 448, 351, 618, 466, 342, 254, 432, 306, 219, 148,
                    93,
                ],
                0.25,
                0.35,
                0.,
            ),
            Death => (
                &[
                    296, 413, 547, 611, 611, 611, 611, 611, 602, 585, 562, 534, 504, 471, 436, 400,
                    362, 325, 289, 255, 223, 194, 167, 142, 118, 96, 76, 58,
                ],
                0.25,
                0.65,
                0.,
            ),
            Flagpole | Complete | Firework => unreachable!("Используется запись OGG"),
        }
    }
    fn samples(self) -> Vec<f32> {
        if matches!(self, Self::Toy) {
            return crate::coin::CoinGrabSfx::new(RATE as u32).collect();
        }
        let (notes, duty, triangle, noise) = self.voice();
        let n = notes.len() * FRAME;
        let mut samples = Vec::with_capacity(n);
        let mut phase = 0f32;
        let mut lfsr = Noise::new();
        let mut filtered = 0.;
        let bent = matches!(self, Self::Shot);
        for (frame, &hz) in notes.iter().enumerate() {
            // Quantize the pulse timer and volume as on an 8-bit console.
            let clock = 1_789_773. / 16.;
            let timer = (clock / hz as f32).round();
            let next = (clock / *notes.get(frame + 1).unwrap_or(&hz) as f32).round();
            let t = frame as f32 / notes.len() as f32;
            let env = match self {
                Self::Shot => 0.95 * (1. - t).powf(1.35),
                Self::Break => (1. - t) * (1. - (frame % 4) as f32 * 0.2),
                Self::Grow | Self::Reveal => 1. - t * 0.48,
                _ => 1. - t * t,
            };
            let volume = (env * 15.).round() / 15.;
            for i in 0..FRAME {
                // A sliding timer prevents gaps between adjacent pitches.
                let sweep = if bent {
                    (i * 8 / FRAME) as f32 / 8.
                } else {
                    0.
                };
                let step = clock / (timer + (next - timer) * sweep).round() / RATE as f32;
                phase = (phase + step * 0.5).fract();
                let pulse = chip::pulse((phase * 2.).fract(), duty);
                let tri = chip::triangle(phase);
                if i % 6 == 0 {
                    lfsr.advance()
                }
                let sample = pulse * 0.72 + tri * triangle + lfsr.level() * noise;
                filtered += if bent { 0.31 } else { 0.64 } * (sample - filtered);
                let gate = chip::envelope(frame * FRAME + i, n, 20, 100);
                samples.push(filtered * volume * gate * (7000. / 32767.));
            }
        }
        samples
    }
}

impl Fx {
    fn clip(self) -> SamplesBuffer<f32> {
        let ogg: &[u8] = match self {
            Self::Flagpole => include_bytes!("../assets/flagpole.ogg"),
            Self::Complete => include_bytes!("../assets/level-complete.ogg"),
            Self::Firework => include_bytes!("../assets/firework.ogg"),
            Self::Jump => return jump::recording(),
            _ => return SamplesBuffer::new(1, RATE as u32, self.samples()),
        };
        let decoder = Decoder::new_vorbis(std::io::Cursor::new(ogg)).expect("Ошибка чтения OGG");
        SamplesBuffer::new(
            decoder.channels(),
            decoder.sample_rate(),
            decoder.convert_samples::<f32>().collect::<Vec<_>>(),
        )
    }
    fn gain(self) -> f32 {
        match self {
            Self::Jump => JUMP_GAIN,
            Self::Firework => 0.66,
            Self::Complete => 0.86,
            _ => 1.,
        }
    }
}
const EFFECTS: [Fx; 13] = [
    Fx::Jump,
    Fx::Toy,
    Fx::Bump,
    Fx::Break,
    Fx::Stomp,
    Fx::Reveal,
    Fx::Grow,
    Fx::Shot,
    Fx::Shrink,
    Fx::Death,
    Fx::Flagpole,
    Fx::Complete,
    Fx::Firework,
];
enum Command {
    Volume(f32),
    Play(Fx),
    Silence,
    Exit,
}

fn run(commands: mpsc::Receiver<Command>) -> Result<(), Box<dyn std::error::Error>> {
    // OutputStream должен жить до конца воспроизведения.
    let (_stream, handle) = OutputStream::try_default()?;
    let music = Sink::try_new(&handle)?;
    music.set_volume(0.);
    music.append(crate::music::Theme::new());
    let samples = EFFECTS.map(Fx::clip);
    let mut active: [Option<Sink>; EFFECTS.len()] = std::array::from_fn(|_| None);
    for cmd in commands {
        match cmd {
            Command::Volume(value) => music.set_volume(value),
            Command::Play(fx) => {
                let channel = fx as usize;
                let sink = Sink::try_new(&handle)?;
                sink.set_volume(fx.gain());
                sink.append(samples[channel].clone());
                active[channel] = Some(sink);
            }
            Command::Silence => active.fill_with(|| None),
            Command::Exit => break,
        }
    }
    Ok(())
}

pub struct Bank {
    tx: mpsc::Sender<Command>,
    worker: Option<thread::JoinHandle<()>>,
    volume: f32,
}
impl Bank {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            if let Err(e) = run(rx) {
                eprintln!("Ошибка вывода звука: {e}")
            }
        });
        Self {
            tx,
            worker: Some(worker),
            volume: 0.,
        }
    }
    pub fn music(&mut self, volume: f32) {
        if self.volume != volume {
            let _ = self.tx.send(Command::Volume(volume));
            self.volume = volume;
        }
    }
    pub fn silence_effects(&self) {
        let _ = self.tx.send(Command::Silence);
    }
    pub fn play(&self, fx: Fx) {
        let _ = self.tx.send(Command::Play(fx));
    }
}
impl Drop for Bank {
    fn drop(&mut self) {
        let _ = self.tx.send(Command::Exit);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn effects_have_valid_pcm() {
    let mut preview = Vec::new();
    for (i, fx) in EFFECTS.into_iter().enumerate() {
        assert_eq!(i, fx as usize);
        let pcm: Vec<_> =
            rodio::source::UniformSourceIterator::<_, f32>::new(fx.clip(), 1, RATE as u32)
                .map(|v| v * fx.gain())
                .collect();
        let peak = pcm.iter().copied().map(f32::abs).fold(0., f32::max);
        assert!((0.06..0.74).contains(&peak));
        preview.extend(pcm);
        preview.resize(preview.len() + FRAME * 13, 0.);
    }
    chip::save_wav("target/effects.wav", &preview);
}

#[test]
#[ignore = "Для проверки нужен звуковой выход"]
fn output_stream_smoke() {
    use std::time::Duration;
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || run(rx).map_err(|e| e.to_string()));
    tx.send(Command::Volume(0.24)).unwrap();
    thread::sleep(Duration::from_millis(1600));
    tx.send(Command::Play(Fx::Jump)).unwrap();
    thread::sleep(Duration::from_millis(450));
    tx.send(Command::Play(Fx::Toy)).unwrap();
    thread::sleep(Duration::from_millis(450));
    tx.send(Command::Exit).unwrap();
    worker.join().unwrap().unwrap();
}
