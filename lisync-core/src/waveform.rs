use std::path::Path;

use rodio::Source;

use crate::audio::decode;
use crate::error::Result;

pub const PEAKS_PER_SECOND: u32 = 100;

pub fn load_peaks(path: &Path) -> Result<Vec<[f32; 2]>> {
    let source = decode(path)?;
    let channels = u64::from(source.channels().get());
    let rate = u64::from(source.sample_rate().get());
    Ok(peaks(source, channels, rate))
}

fn peaks(samples: impl Iterator<Item = f32>, channels: u64, rate: u64) -> Vec<[f32; 2]> {
    let mut peaks: Vec<[f32; 2]> = Vec::new();
    for (index, sample) in (0u64..).zip(samples) {
        let frame = index / channels;
        let group = (frame * u64::from(PEAKS_PER_SECOND) / rate) as usize;
        if group == peaks.len() {
            peaks.push([sample, sample]);
        } else if let Some([lowest, highest]) = peaks.last_mut() {
            *lowest = lowest.min(sample);
            *highest = highest.max(sample);
        }
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;
    const RATE: u64 = 200;

    #[test]
    fn takes_the_lowest_and_highest_sample_of_each_group() {
        let samples = [0.1, -0.5, 0.2, 0.3];
        assert_eq!(
            peaks(samples.into_iter(), 1, RATE),
            [[-0.5, 0.1], [0.2, 0.3]]
        );
    }

    #[test]
    fn leftover_samples_make_a_last_peak() {
        let samples = [0.1, 0.2, -0.9];
        assert_eq!(
            peaks(samples.into_iter(), 1, RATE),
            [[0.1, 0.2], [-0.9, -0.9]]
        );
    }

    #[test]
    fn all_channels_of_a_frame_go_into_the_same_peak() {
        let samples = [0.1, -0.4, 0.3, 0.2, 0.5, 0.0, 0.1, 0.1];
        assert_eq!(
            peaks(samples.into_iter(), 2, RATE),
            [[-0.4, 0.3], [0.0, 0.5]]
        );
    }

    #[test]
    fn a_second_that_does_not_split_evenly_still_has_100_peaks() {
        let one_second = std::iter::repeat_n(0.0, 22_050);
        assert_eq!(peaks(one_second, 1, 22_050).len(), 100);
    }

    #[test]
    fn no_samples_make_no_peaks() {
        assert!(peaks(std::iter::empty(), 1, RATE).is_empty());
    }
}
