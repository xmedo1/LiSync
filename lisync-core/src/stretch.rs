use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use signalsmith_stretch::Stretch as Signalsmith;

pub const MIN_SPEED: f32 = 0.5;
pub const MAX_SPEED: f32 = 2.0;
const BLOCK_FRAMES: usize = 256;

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
    stretcher: Signalsmith,
    channels: usize,
    rate: f64,
    start: f64,
    read_frames: u64,
    input: Vec<Sample>,
    output: Vec<Sample>,
    next: usize,
    stretching: bool,
    carry: f64,
    finished: bool,
}

impl<S: Source> Stretch<S> {
    pub fn new(inner: S, control: Control) -> Stretch<S> {
        let channels = inner.channels().get();
        let rate = inner.sample_rate().get();
        control.set_position(0.0);
        Stretch {
            inner,
            control,
            stretcher: Signalsmith::preset_default(u32::from(channels), rate),
            channels: usize::from(channels),
            rate: f64::from(rate),
            start: 0.0,
            read_frames: 0,
            input: Vec::new(),
            output: Vec::new(),
            next: 0,
            stretching: false,
            carry: 0.0,
            finished: false,
        }
    }

    fn refill(&mut self) -> bool {
        self.output.clear();
        self.next = 0;
        if self.finished {
            return false;
        }
        let speed = self.control.speed();
        if speed == 1.0 && self.stretching {
            self.stretching = false;
            self.flush();
        } else if speed == 1.0 {
            self.read_block();
            self.output.extend_from_slice(&self.input);
            self.finished = self.input.is_empty();
        } else {
            if !self.stretching {
                self.stretching = true;
                self.stretcher.reset();
                self.carry = 0.0;
            }
            self.stretch_block(speed);
        }
        self.publish_position(speed);
        true
    }

    fn read_block(&mut self) {
        self.input.clear();
        self.input
            .extend(self.inner.by_ref().take(BLOCK_FRAMES * self.channels));
        self.input
            .truncate(self.input.len() - self.input.len() % self.channels);
        self.read_frames += (self.input.len() / self.channels) as u64;
    }

    fn stretch_block(&mut self, speed: f32) {
        self.read_block();
        let frames = self.input.len() / self.channels;
        if frames == 0 {
            self.finished = true;
            self.flush();
            return;
        }
        let exact = frames as f64 / f64::from(speed) + self.carry;
        let out_frames = exact.floor();
        self.carry = exact - out_frames;
        self.output.resize(out_frames as usize * self.channels, 0.0);
        self.stretcher.process(&self.input, &mut self.output);
    }

    fn flush(&mut self) {
        let frames = self.stretcher.output_latency();
        self.output.resize(frames * self.channels, 0.0);
        self.stretcher.flush(&mut self.output);
    }

    fn publish_position(&self, speed: f32) {
        let lag = if self.stretching {
            self.stretcher.input_latency() as f64
                + self.stretcher.output_latency() as f64 * f64::from(speed)
        } else {
            0.0
        };
        let frames = self.read_frames as f64 - lag;
        self.control.set_position(self.start + frames / self.rate);
    }
}

impl<S: Source> Iterator for Stretch<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        while self.next == self.output.len() {
            if !self.refill() {
                return None;
            }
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

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(position)?;
        self.stretcher.reset();
        self.output.clear();
        self.next = 0;
        self.carry = 0.0;
        self.finished = false;
        self.start = position.as_secs_f64();
        self.read_frames = 0;
        self.control.set_position(self.start);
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

    fn played(speed: f32, seconds: f32) -> Vec<f32> {
        let control = Control::default();
        control.set_speed(speed);
        Stretch::new(tone(seconds), control).collect()
    }

    fn seconds(samples: &[f32]) -> f32 {
        samples.len() as f32 / 2.0 / RATE as f32
    }

    fn pitch(samples: &[f32]) -> f32 {
        let mut crossings = 0;
        for pair in samples.windows(2) {
            if (pair[0] < 0.0) != (pair[1] < 0.0) {
                crossings += 1;
            }
        }
        crossings as f32 / 2.0 / seconds(samples)
    }

    #[test]
    fn normal_speed_plays_the_song_untouched() {
        let original: Vec<f32> = tone(1.0).collect();
        assert!(played(1.0, 1.0) == original);
    }

    #[test]
    fn slower_plays_longer_and_faster_plays_shorter() {
        let slow = seconds(&played(0.5, 1.0));
        let fast = seconds(&played(2.0, 1.0));
        assert!((2.0..2.2).contains(&slow), "slow was {slow} s");
        assert!((0.5..0.7).contains(&fast), "fast was {fast} s");
    }

    #[test]
    fn the_pitch_stays_the_same_when_slower() {
        let samples = played(0.5, 2.0);
        let middle = &samples[RATE as usize * 2..RATE as usize * 6];
        let pitch = pitch(middle);
        assert!((430.0..450.0).contains(&pitch), "pitch was {pitch} Hz");
    }

    #[test]
    fn the_position_moves_in_the_songs_own_time() {
        let control = Control::default();
        control.set_speed(0.5);
        let mut stretch = Stretch::new(tone(4.0), control.clone());
        let one_second = RATE as usize * 2;
        stretch.by_ref().take(one_second).count();
        let before = control.position().as_secs_f32();
        stretch.by_ref().take(one_second).count();
        let after = control.position().as_secs_f32();
        assert!(
            (after - before - 0.5).abs() < 0.02,
            "moved {} s",
            after - before
        );
    }

    #[test]
    fn the_position_is_behind_what_was_read_while_stretching() {
        let control = Control::default();
        control.set_speed(0.5);
        let mut stretch = Stretch::new(tone(4.0), control.clone());
        stretch.by_ref().take(RATE as usize * 2).count();
        assert!(control.position() < Duration::from_millis(500));
    }

    #[test]
    fn the_speed_can_change_while_playing() {
        let control = Control::default();
        let mut stretch = Stretch::new(tone(2.0), control.clone());
        let first = stretch.by_ref().take(RATE as usize).count();
        control.set_speed(0.5);
        let slow = stretch.by_ref().take(RATE as usize * 2).count();
        control.set_speed(1.0);
        assert_eq!(first, RATE as usize);
        assert_eq!(slow, RATE as usize * 2);
        assert!(stretch.count() > 0);
    }

    #[test]
    fn seeking_moves_the_position() {
        let control = Control::default();
        let mut stretch = Stretch::new(tone(2.0), control.clone());
        stretch.try_seek(Duration::from_millis(1_500)).unwrap();
        assert_eq!(control.position(), Duration::from_millis(1_500));
        let rest = stretch.count() as f32 / 2.0 / RATE as f32;
        assert!((rest - 0.5).abs() < 0.01, "rest was {rest}");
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
