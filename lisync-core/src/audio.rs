use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::error::{Error, Result};
use crate::stretch::{Control, Stretch};

pub struct AudioPlayer {
    player: Player,
    path: PathBuf,
    duration: Duration,
    control: Control,
    _sink: MixerDeviceSink,
}

impl AudioPlayer {
    pub fn open(path: &Path) -> Result<AudioPlayer> {
        let mut sink = DeviceSinkBuilder::open_default_sink()?;
        sink.log_on_drop(false);
        let player = Player::connect_new(sink.mixer());
        player.pause();
        let control = Control::default();
        let duration = append_song(&player, path, &control)?;

        Ok(AudioPlayer {
            player,
            path: path.to_path_buf(),
            duration,
            control,
            _sink: sink,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn play(&self) {
        self.player.play();
    }

    pub fn toggle_pause(&self) -> Result<()> {
        if self.is_finished() {
            append_song(&self.player, &self.path, &self.control)?;
            self.player.play();
        } else if self.player.is_paused() {
            self.player.play();
        } else {
            self.player.pause();
        }
        Ok(())
    }

    pub fn is_paused(&self) -> bool {
        self.player.is_paused()
    }

    pub fn position(&self) -> Duration {
        self.control.position()
    }

    pub fn seek(&self, position: Duration) -> Result<()> {
        // The decoder fails when asked to seek past the end, so treat that as reaching the end
        if position >= self.duration {
            self.player.stop();
            return Ok(());
        }
        if self.is_finished() {
            self.player.pause();
            append_song(&self.player, &self.path, &self.control)?;
        }
        self.player.try_seek(position)?;
        Ok(())
    }

    pub fn duration(&self) -> Option<Duration> {
        if self.duration == Duration::MAX {
            None
        } else {
            Some(self.duration)
        }
    }

    pub fn is_finished(&self) -> bool {
        self.player.empty()
    }

    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(loudness(volume));
    }

    pub fn set_speed(&self, speed: f32) {
        self.control.set_speed(speed);
    }
}

fn loudness(volume: f32) -> f32 {
    if volume.is_nan() {
        return 0.0;
    }
    let volume = volume.clamp(0.0, 1.0);
    volume * volume
}

pub(crate) fn decode(path: &Path) -> Result<Decoder<BufReader<File>>> {
    let file = File::open(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Decoder::try_from(file)?)
}

// The player forgets a song once it ends, so it is decoded again from the file to play it once more
fn append_song(player: &Player, path: &Path, control: &Control) -> Result<Duration> {
    let source = decode(path)?;
    let duration = source.total_duration().unwrap_or(Duration::MAX);
    player.append(Stretch::new(source, control.clone())?);
    Ok(duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loudness_grows_slowly_at_first() {
        assert_eq!(loudness(0.0), 0.0);
        assert_eq!(loudness(0.5), 0.25);
        assert_eq!(loudness(1.0), 1.0);
    }

    #[test]
    fn loudness_stays_between_silent_and_full() {
        assert_eq!(loudness(-1.0), 0.0);
        assert_eq!(loudness(2.0), 1.0);
        assert_eq!(loudness(f32::NAN), 0.0);
    }
}
