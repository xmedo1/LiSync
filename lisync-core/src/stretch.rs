use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use wsola::TimeStretch;

use crate::error::Result;

pub const MIN_SPEED: f32 = 0.5;
pub const MAX_SPEED: f32 = 2.0;
const CHUNK_FRAMES: usize = 1024;

#[derive(Clone)]
pub struct Control {
    speed: Arc<AtomicU32>,
    position_micros: Arc<AtomicU64>,
}

impl Default for Control {
    fn default() -> Control {
        Control {
            speed: Arc::new(AtomicU32::new(1.0_f32.to_bits())),
            position_micros: Arc::new(AtomicU64::new(0)),
        }
    }
}

impl Control {
    pub fn speed(&self) -> f32 {
        f32::from_bits(self.speed.load(Ordering::Relaxed))
    }

    pub fn set_speed(&self, speed: f32) {
        let speed = if speed.is_nan() {
            1.0
        } else {
            speed.clamp(MIN_SPEED, MAX_SPEED)
        };
        self.speed.store(speed.to_bits(), Ordering::Relaxed);
    }

    pub fn position(&self) -> Duration {
        Duration::from_micros(self.position_micros.load(Ordering::Relaxed))
    }

    fn set_position(&self, seconds: f64) {
        self.position_micros
            .store((seconds.max(0.0) * 1_000_000.0) as u64, Ordering::Relaxed);
    }
}

pub struct Stretch<S> {
    inner: S,
    control: Control,
    stretcher: TimeStretch,
    start: f64,
    song_frames: f64,
    output: Vec<Sample>,
    next: usize,
    output_speed: f32,
    finished: bool,
}

impl<S: Source> Stretch<S> {
    pub fn new(inner: S, control: Control) -> Result<Stretch<S>> {
        let stretcher = TimeStretch::new(inner.sample_rate(), inner.channels())?;
        control.set_position(0.0);
        Ok(Stretch {
            inner,
            control,
            stretcher,
            start: 0.0,
            song_frames: 0.0,
            output: Vec::new(),
            next: 0,
            output_speed: 1.0,
            finished: false,
        })
    }

    fn channels_usize(&self) -> usize {
        usize::from(self.inner.channels().get())
    }

    fn refill(&mut self) -> bool {
        let played_frames = (self.output.len() / self.channels_usize()) as f64;
        self.song_frames += played_frames * f64::from(self.output_speed);
        self.publish_position();

        self.output_speed = self.control.speed();
        self.stretcher.set_tempo(self.output_speed);
        self.next = 0;
        self.output
            .resize(self.stretcher.min_output_buff_size(), 0.0);
        loop {
            if let Ok(written) = self.stretcher.pull(&mut self.output) {
                self.output.truncate(written);
                return true;
            }
            if self.finished {
                self.output.clear();
                return false;
            }
            self.read_chunk();
        }
    }

    fn read_chunk(&mut self) {
        let channels = self.channels_usize();
        let chunk_samples = CHUNK_FRAMES * channels;
        let mut chunk = Vec::with_capacity(chunk_samples);
        for sample in self.inner.by_ref().take(chunk_samples) {
            chunk.push(sample);
        }
        chunk.truncate(chunk.len() - chunk.len() % channels);
        self.stretcher.push(&chunk);
        if chunk.len() < chunk_samples {
            self.finished = true;
            self.stretcher.set_draining();
        }
    }

    fn publish_position(&self) {
        let rate = f64::from(self.inner.sample_rate().get());
        self.control
            .set_position(self.start + self.song_frames / rate);
    }
}

impl<S: Source> Iterator for Stretch<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        if self.next == self.output.len() && !self.refill() {
            return None;
        }
        let sample = self.output[self.next];
        self.next += 1;
        Some(sample)
    }
}

impl<S: Source> Source for Stretch<S> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }

    fn try_seek(&mut self, position: Duration) -> std::result::Result<(), SeekError> {
        self.inner.try_seek(position)?;
        self.stretcher.reset();
        self.output.clear();
        self.next = 0;
        self.finished = false;
        self.start = position.as_secs_f64();
        self.song_frames = 0.0;
        self.publish_position();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    use std::num::NonZero;

    const RATE: u32 = 44_100;

    fn tone(seconds: f32) -> SamplesBuffer {
        let frames = (seconds * RATE as f32) as usize;
        let mut samples = Vec::with_capacity(frames * 2);
        for frame in 0..frames {
            let value = (frame as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin() * 0.5;
            samples.push(value);
            samples.push(value);
        }
        SamplesBuffer::new(
            NonZero::new(2).unwrap(),
            NonZero::new(RATE).unwrap(),
            samples,
        )
    }

    fn played_seconds(speed: f32) -> f32 {
        let control = Control::default();
        control.set_speed(speed);
        let samples = Stretch::new(tone(2.0), control).unwrap().count();
        samples as f32 / 2.0 / RATE as f32
    }

    #[test]
    fn slower_plays_longer_and_faster_plays_shorter() {
        assert!((played_seconds(1.0) - 2.0).abs() < 0.05);
        assert!((played_seconds(0.5) - 4.0).abs() < 0.1);
        assert!((played_seconds(2.0) - 1.0).abs() < 0.05);
    }

    #[test]
    fn the_position_is_in_the_songs_own_time() {
        let control = Control::default();
        control.set_speed(0.5);
        let mut stretch = Stretch::new(tone(2.0), control.clone()).unwrap();
        for _ in 0..RATE * 2 {
            stretch.next();
        }
        let position = control.position().as_secs_f32();
        assert!((position - 0.5).abs() < 0.05, "position was {position}");
    }

    #[test]
    fn seeking_moves_the_position() {
        let control = Control::default();
        let mut stretch = Stretch::new(tone(2.0), control.clone()).unwrap();
        stretch.try_seek(Duration::from_millis(1_500)).unwrap();
        assert_eq!(control.position(), Duration::from_millis(1_500));
        let rest = stretch.count() as f32 / 2.0 / RATE as f32;
        assert!((rest - 0.5).abs() < 0.05, "rest was {rest}");
    }

    #[test]
    fn the_speed_stays_in_range() {
        let control = Control::default();
        control.set_speed(10.0);
        assert_eq!(control.speed(), MAX_SPEED);
        control.set_speed(0.0);
        assert_eq!(control.speed(), MIN_SPEED);
        control.set_speed(f32::NAN);
        assert_eq!(control.speed(), 1.0);
    }
}
