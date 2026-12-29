//! Встроенная четырёхголосная MIDI-партитура. Sequenced by P.J. Barnes.
use crate::chip::{Noise, RATE};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use rodio::Source;
use std::time::Duration;

const MIDI: &[u8] = include_bytes!("../assets/overworld.mid");
const CPU: u64 = 1_789_773;
const DECAY: usize = RATE * 120 / 1000;
const CLICK: usize = RATE * 30 / 1000;

#[derive(Clone, Copy)]
struct Note {
    start: usize,
    end: usize,
    period: u64,
}
#[derive(Default)]
struct Track {
    notes: Vec<Note>,
    cursor: usize,
}
impl Track {
    fn add(&mut self, start: usize, end: usize, pitch: u8, triangle: bool) {
        let hz = 440.0 * 2f64.powf((pitch as f64 - 69.) / 12.);
        let divider = if triangle { 32 } else { 16 };
        let timer = (CPU as f64 / (divider as f64 * hz)).round() as u64;
        self.notes.push(Note {
            start,
            end,
            period: timer * divider * RATE as u64,
        });
    }
    fn active(&mut self, pos: usize) -> Option<(usize, Note)> {
        while self.cursor < self.notes.len() && self.notes[self.cursor].end <= pos {
            self.cursor += 1
        }
        let n = *self.notes.get(self.cursor)?;
        Some((pos.checked_sub(n.start)?, n))
    }

    fn pulse(&mut self, pos: usize, high_steps: u64) -> f32 {
        let Some((age, n)) = self.active(pos) else {
            return 0.;
        };
        if age >= DECAY {
            return 0.;
        }
        let step = age as u64 * CPU * 8 / n.period % 8;
        let wave = if (1..=high_steps).contains(&step) {
            1.
        } else {
            -1.
        };
        wave * (1. - age as f32 / DECAY as f32)
    }

    fn triangle(&mut self, pos: usize) -> f32 {
        let Some((age, n)) = self.active(pos) else {
            return 0.;
        };
        let step = age as u64 * CPU * 32 / n.period % 32;
        crate::chip::triangle(step as f32 / 32.)
    }
}

pub struct Theme {
    tracks: [Track; 3],
    end: usize,
    pos: usize,
    clicks: Vec<(usize, u64)>,
    hit: usize,
    noise: Noise,
    clock: u64,
}
impl Theme {
    pub fn new() -> Self {
        let midi = Smf::parse(MIDI).expect("Повреждён встроенный overworld.mid");
        let Timing::Metrical(ppq) = midi.header.timing else {
            panic!("Ожидалось метрическое время MIDI")
        };
        let quarter = u64::from(ppq.as_int());
        // В этом файле один темп, продублированный в каждой дорожке.
        let tempo = midi
            .tracks
            .iter()
            .flatten()
            .find_map(|event| match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => Some(u64::from(t.as_int())),
                _ => None,
            })
            .expect("Не найден темп MIDI");
        let sample = |tick: u64| {
            let scale = quarter * 1_000_000;
            ((tick * tempo * RATE as u64 + scale / 2) / scale) as usize
        };
        let mut tracks: [Track; 3] = Default::default();
        let mut clicks = Vec::new();
        let mut last = 0;
        for events in &midi.tracks {
            let mut tick = 0;
            let mut active = None;
            for event in events {
                tick += u64::from(event.delta.as_int());
                let TrackEventKind::Midi { channel, message } = event.kind else {
                    continue;
                };
                let channel = channel.as_int() as usize;
                let pos = sample(tick);
                match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        if channel == 9 {
                            // В партии ударных только закрытый хай-хэт.
                            clicks.push((pos, 32 * RATE as u64));
                        } else {
                            assert!(active.is_none(), "Ожидалась одноголосная партия");
                            active = Some((pos, key.as_int()));
                        }
                    }
                    MidiMessage::NoteOff { .. } | MidiMessage::NoteOn { .. } if channel < 3 => {
                        let (start, pitch) = active.take().expect("Пропущено начало ноты");
                        tracks[channel].add(start, pos, pitch, channel == 2);
                    }
                    _ => {}
                }
            }
            last = last.max(tick);
        }
        // Дополним последний такт 4/4 тишиной, сохранив сетку при повторе.
        let bar = 4 * quarter;
        Self {
            tracks,
            end: sample(last.div_ceil(bar) * bar),
            pos: 0,
            clicks,
            hit: 0,
            noise: Noise::new(),
            clock: 0,
        }
    }
    fn percussion(&mut self) -> f32 {
        let Some(&(start, period)) = self.clicks.get(self.hit) else {
            return 0.;
        };
        let Some(age) = self.pos.checked_sub(start) else {
            return 0.;
        };
        if age == CLICK {
            self.hit += 1;
            self.clock = 0;
            return 0.;
        }
        self.clock += CPU;
        while self.clock >= period {
            self.noise.advance();
            self.clock -= period
        }
        self.noise.level() * (1. - age as f32 / CLICK as f32)
    }

    fn rewind(&mut self) {
        self.pos = 0;
        for track in &mut self.tracks {
            track.cursor = 0;
        }
        self.hit = 0;
        self.noise = Noise::new();
        self.clock = 0;
    }
}
impl Iterator for Theme {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.pos == self.end {
            self.rewind()
        }

        let lead = self.tracks[0].pulse(self.pos, 4);
        let harmony = self.tracks[1].pulse(self.pos, 2);
        let bass = self.tracks[2].triangle(self.pos);
        let click = self.percussion();
        self.pos += 1;
        Some(0.26 * (lead + 0.7 * harmony) + 0.17 * bass + 0.13 * click)
    }
}
impl Source for Theme {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        RATE as u32
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn midi_tracks() {
        let theme = Theme::new();
        assert_eq!(
            theme.tracks.each_ref().map(|t| t.notes.len()),
            [299, 311, 291]
        );
        assert_eq!(theme.clicks.len(), 378);
        assert_eq!(theme.end, (148. * 0.571428 * 44100_f64).round() as usize);
        for track in &theme.tracks {
            assert!(track.notes.windows(2).all(|w| w[0].end <= w[1].start));
            assert!(
                track
                    .notes
                    .iter()
                    .all(|n| n.start < n.end && n.end <= theme.end)
            );
        }
        assert!(theme.clicks.last().unwrap().0 + CLICK < theme.end);
    }

    #[test]
    fn streaming_loop() {
        let mut theme = Theme::new();
        let end = theme.end;
        let first: Vec<_> = theme.by_ref().take(end).collect();
        assert!(first.iter().all(|v| v.is_finite() && v.abs() < 1.));
        assert!(first.iter().any(|v| v.abs() > 0.2));
        assert!(theme.take(end).eq(first.iter().copied()));
        crate::chip::save_wav("target/overworld.wav", &first);
    }
}
