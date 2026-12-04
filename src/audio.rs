use std::fs::File;
use std::path::Path;
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};

use crate::error::{Error, Result};

pub struct AudioPlayer {
    player: Player,
    duration: Duration,
    _sink: MixerDeviceSink,
}

impl AudioPlayer {
    pub fn open(path: &Path) -> Result<AudioPlayer> {
        let file = File::open(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let source = Decoder::try_from(file)?;
        let duration = source.total_duration().unwrap_or(Duration::MAX);

        let mut sink = DeviceSinkBuilder::open_default_sink()?;
        sink.log_on_drop(false);
        let player = Player::connect_new(sink.mixer());
        player.pause();
        player.append(source);

        Ok(AudioPlayer {
            player,
            duration,
            _sink: sink,
        })
    }

    pub fn play(&self) {
        self.player.play();
    }

    pub fn toggle_pause(&self) {
        if self.player.is_paused() {
            self.player.play();
        } else {
            self.player.pause();
        }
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
        self.player.try_seek(position)?;
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.player.empty()
    }
}
