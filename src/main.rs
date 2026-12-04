mod audio;
mod error;
mod lyrics;

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};

use audio::AudioPlayer;
use lyrics::{Lyrics, format_time};

const USAGE: &str = "usage: lisync <audio file> <lyrics file>";
const HELP: &str = "Spacebar: play/pause | <- / ->: seek 5s | Enter: set time | Backspace: take it back | s: save | q: quit";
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

    let mut lyrics = Lyrics::load(&lyrics_path)?;
    let audio = AudioPlayer::open(&audio_path)?;

    terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, cursor::Hide)?;
    audio.play();
    let lrc_path = audio_path.with_extension("lrc");
    let result = handle_keys(&audio, &mut lyrics, &lrc_path);
    execute!(io::stdout(), cursor::Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    result
}

fn handle_keys(
    audio: &AudioPlayer,
    lyrics: &mut Lyrics,
    lrc_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut next = 0;
    let mut status = String::new();
    while !audio.is_finished() {
        draw(audio, lyrics, next, &status)?;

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
            KeyCode::Enter => {
                if lyrics.stamp(next, audio.position()) {
                    next += 1;
                }
            }
            KeyCode::Backspace => {
                if let Some(index) = lyrics.unstamp_last() {
                    next = index;
                    let start = lyrics.last_time_before(index).unwrap_or(Duration::ZERO);
                    audio.seek(start)?;
                }
            }
            KeyCode::Char('s') => match lyrics.save_lrc(lrc_path) {
                Ok(()) => status = format!("Saved {}", lrc_path.display()),
                Err(error) => status = error.to_string(),
            },
            KeyCode::Char('q') | KeyCode::Esc => break,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
            _ => {}
        }
    }
    Ok(())
}

fn draw(audio: &AudioPlayer, lyrics: &Lyrics, next: usize, status: &str) -> io::Result<()> {
    let mut out = io::stdout();
    queue!(out, cursor::MoveTo(0, 0), terminal::Clear(ClearType::All))?;
    write!(out, "{HELP}\r\n\r\n")?;
    write!(
        out,
        "{}   synced {}/{}\r\n\r\n",
        format_time(audio.position()),
        lyrics.synced_count(),
        lyrics.lines.len()
    )?;
    write!(out, "> {}\r\n", line_text(lyrics, next))?;
    write!(out, "  {}\r\n", line_text(lyrics, next + 1))?;
    write!(out, "\r\n{status}\r\n")?;
    out.flush()
}

fn line_text(lyrics: &Lyrics, index: usize) -> &str {
    match lyrics.lines.get(index) {
        Some(line) => &line.text,
        None => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_text_is_empty_past_the_end() {
        let lyrics = Lyrics::from_text("One\nTwo");
        assert_eq!(line_text(&lyrics, 1), "Two");
        assert_eq!(line_text(&lyrics, 2), "");
    }
}
