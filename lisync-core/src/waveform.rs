use std::path::Path;

use rodio::Source;

use crate::audio::decode;
use crate::error::Result;

pub const PEAKS_PER_SECOND: u32 = 100;

pub fn load_peaks(path: &Path) -> Result<Vec<f32>> {
    let source = decode(path)?;
    let samples_per_second = source.sample_rate().get() * u32::from(source.channels().get());
    let samples_per_peak = (samples_per_second / PEAKS_PER_SECOND).max(1) as usize;
    Ok(peaks(source, samples_per_peak))
}

// the loudest sample of every group, so the waveform can be drawn without keeping millions of samples
fn peaks(samples: impl Iterator<Item = f32>, samples_per_peak: usize) -> Vec<f32> {
    let mut peaks = Vec::new();
    let mut peak = 0.0;
    let mut count = 0;
    for sample in samples {
        peak = f32::max(peak, sample.abs());
        count += 1;
        if count == samples_per_peak {
            peaks.push(peak);
            peak = 0.0;
            count = 0;
        }
    }
    if count > 0 {
        peaks.push(peak);
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_loudest_sample_of_each_group() {
        let samples = [0.1, -0.5, 0.2, 0.3];
        assert_eq!(peaks(samples.into_iter(), 2), [0.5, 0.3]);
    }

    #[test]
    fn leftover_samples_make_a_last_peak() {
        let samples = [0.1, 0.2, -0.9];
        assert_eq!(peaks(samples.into_iter(), 2), [0.2, 0.9]);
    }

    #[test]
    fn no_samples_make_no_peaks() {
        assert!(peaks(std::iter::empty(), 2).is_empty());
    }
}
