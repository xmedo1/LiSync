use std::error::Error;
use std::fs::File;
use std::path::Path;
use std::time::Duration;

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

pub struct AudioPlayer {
    player: Player,
    _sink: MixerDeviceSink,
}

impl AudioPlayer {
    pub fn open(path: &Path) -> Result<AudioPlayer, Box<dyn Error>> {
        let file = File::open(path)?;
        let source = Decoder::try_from(file)?;

        let sink = DeviceSinkBuilder::open_default_sink()?;
        let player = Player::connect_new(sink.mixer());
        player.pause();
        player.append(source);

        Ok(AudioPlayer {
            player,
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

    pub fn seek(&self, position: Duration) -> Result<(), Box<dyn Error>> {
        self.player.try_seek(position)?;
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.player.empty()
    }
}
