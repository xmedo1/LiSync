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
use crossterm::terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{cursor, execute, queue};

use audio::AudioPlayer;
use lyrics::Lyrics;

const USAGE: &str = "usage: lisync <audio file> <lyrics file>";
const HELP: &str =
    "Spacebar: play/pause | <- / ->: seek 5s | Enter: set time | Backspace: take it back | q: quit";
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
    let result = handle_keys(&audio, &mut lyrics);
    execute!(io::stdout(), cursor::Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    result
}

fn handle_keys(audio: &AudioPlayer, lyrics: &mut Lyrics) -> Result<(), Box<dyn Error>> {
    let mut next = 0;
    while !audio.is_finished() {
        draw(audio, lyrics, next)?;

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
            KeyCode::Char('q') | KeyCode::Esc => break,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
            _ => {}
        }
    }
    Ok(())
}

fn draw(audio: &AudioPlayer, lyrics: &Lyrics, next: usize) -> io::Result<()> {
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
    out.flush()
}

fn line_text(lyrics: &Lyrics, index: usize) -> &str {
    match lyrics.lines.get(index) {
        Some(line) => &line.text,
        None => "",
    }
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

    #[test]
    fn line_text_is_empty_past_the_end() {
        let lyrics = Lyrics::from_text("One\nTwo");
        assert_eq!(line_text(&lyrics, 1), "Two");
        assert_eq!(line_text(&lyrics, 2), "");
    }
}
