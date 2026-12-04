use std::error::Error;
use std::fs::File;
use std::path::Path;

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

    pub fn wait_until_end(&self) {
        self.player.sleep_until_end();
    }
}
