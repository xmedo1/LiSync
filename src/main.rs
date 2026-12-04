mod audio;

use std::env;
use std::error::Error;
use std::path::PathBuf;

use audio::AudioPlayer;

fn main() -> Result<(), Box<dyn Error>> {
    let path = match env::args_os().nth(1) {
        Some(path) => PathBuf::from(path),
        None => return Err("usage: lisync <audio file>".into()),
    };

    let audio = AudioPlayer::open(&path)?;
    audio.play();
    audio.wait_until_end();
    Ok(())
}
