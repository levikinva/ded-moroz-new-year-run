//! SMBDX_Small_Jump.oga, декодированный без изменения частоты и каналов.
use rodio::buffer::SamplesBuffer;

const PCM: &[u8] = include_bytes!("../assets/small-jump.pcm");

pub fn recording() -> SamplesBuffer<f32> {
    let samples: Vec<_> = PCM
        .chunks_exact(2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.)
        .collect();
    SamplesBuffer::new(2, 48000, samples)
}

#[test]
fn jump_recording() {
    use rodio::Source;
    let clip = recording();
    assert_eq!(clip.channels(), 2);
    assert_eq!(clip.sample_rate(), 48000);
    assert_eq!(clip.count(), 27539 * 2);
}
