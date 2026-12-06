use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::error::{Error, Result};

pub struct AudioPlayer {
    player: Player,
    path: PathBuf,
    duration: Duration,
    _sink: MixerDeviceSink,
}

impl AudioPlayer {
    pub fn open(path: &Path) -> Result<AudioPlayer> {
        let mut sink = DeviceSinkBuilder::open_default_sink()?;
        sink.log_on_drop(false);
        let player = Player::connect_new(sink.mixer());
        player.pause();
        let duration = append_song(&player, path)?;

        Ok(AudioPlayer {
            player,
            path: path.to_path_buf(),
            duration,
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
            append_song(&self.player, &self.path)?;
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
        self.player.get_pos()
    }

    pub fn seek(&self, position: Duration) -> Result<()> {
        // The decoder fails when asked to seek past the end, so treat that as reaching the end
        if position >= self.duration {
            self.player.stop();
            return Ok(());
        }
        if self.is_finished() {
            append_song(&self.player, &self.path)?;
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
}

pub(crate) fn decode(path: &Path) -> Result<Decoder<BufReader<File>>> {
    let file = File::open(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Decoder::try_from(file)?)
}

// The player forgets a song once it ends, so it is decoded again from the file to play it once more
fn append_song(player: &Player, path: &Path) -> Result<Duration> {
    let source = decode(path)?;
    let duration = source.total_duration().unwrap_or(Duration::MAX);
    player.append(source);
    Ok(duration)
}
