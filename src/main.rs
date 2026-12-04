mod audio;
mod error;
mod lyrics;

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal;

use audio::AudioPlayer;
use lyrics::Lyrics;

const USAGE: &str = "usage: lisync <audio file> <lyrics file>";
const SEEK_STEP: Duration = Duration::from_secs(5);

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let audio_path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => return Err(USAGE.into()),
    };
    let lyrics_path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => return Err(USAGE.into()),
    };

    let lyrics = Lyrics::load(&lyrics_path)?;
    let audio = AudioPlayer::open(&audio_path)?;

    for line in &lyrics.lines {
        println!("{}", line.text);
    }

    println!("Spacebar: play/pause | <- / ->: seek 5s | q: quit");

    terminal::enable_raw_mode()?;
    audio.play();
    let result = handle_keys(&audio);
    terminal::disable_raw_mode()?;
    println!();
    result
}

fn handle_keys(audio: &AudioPlayer) -> Result<(), Box<dyn Error>> {
    while !audio.is_finished() {
        print!("\r{}", format_time(audio.position()));
        io::stdout().flush()?;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }
        let key = match event::read()? {
            Event::Key(key) => key,
            _ => continue,
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }

        match key.code {
            KeyCode::Char(' ') => audio.toggle_pause(), // spacebar
            KeyCode::Left => audio.seek(audio.position().saturating_sub(SEEK_STEP))?,
            KeyCode::Right => audio.seek(audio.position() + SEEK_STEP)?,
            KeyCode::Char('q') | KeyCode::Esc => break,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
            _ => {}
        }
    }
    Ok(())
}

fn format_time(time: Duration) -> String {
    let seconds = time.as_secs();
    let hundredths = time.subsec_millis() / 10;
    format!("{:02}:{:02}.{hundredths:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_minutes_seconds_and_hundredths() {
        assert_eq!(format_time(Duration::ZERO), "00:00.00");
        assert_eq!(format_time(Duration::from_millis(1_234)), "00:01.23");
        assert_eq!(format_time(Duration::from_millis(75_500)), "01:15.50");
        assert_eq!(format_time(Duration::from_millis(59_999)), "00:59.99");
        assert_eq!(format_time(Duration::from_secs(3600)), "60:00.00");
    }
}
