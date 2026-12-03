use std::env;
use std::error::Error;
use std::fs::File;

use rodio::{Decoder, DeviceSinkBuilder, Player};

fn main() -> Result<(), Box<dyn Error>> {
    let path = match env::args().nth(1) {
        Some(path) => path,
        None => return Err("usage: lisync <audio file>".into()),
    };
    let file = File::open(&path)?;
    let source = Decoder::try_from(file)?;
    let sink = DeviceSinkBuilder::open_default_sink()?;
    let player = Player::connect_new(sink.mixer());
    player.append(source);
    player.sleep_until_end();
    Ok(())
}
