use std::fs;
use std::path::Path;
use std::time::Duration;

use crate::error::{Error, Result};

pub struct Line {
    pub text: String,
    pub time: Option<Duration>,
}

pub struct Lyrics {
    pub lines: Vec<Line>,
}

impl Lyrics {
    pub fn from_text(text: &str) -> Lyrics {
        let mut lines = Vec::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            lines.push(Line {
                text: line.to_string(),
                time: None,
            });
        }
        Lyrics { lines }
    }

    pub fn load(path: &Path) -> Result<Lyrics> {
        let text = fs::read_to_string(path).map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Lyrics::from_text(&text))
    }

    pub fn stamp(&mut self, index: usize, time: Duration) -> bool {
        match self.lines.get_mut(index) {
            Some(line) => {
                line.time = Some(time);
                true
            }
            None => false,
        }
    }

    pub fn unstamp_last(&mut self) -> Option<usize> {
        for index in (0..self.lines.len()).rev() {
            if self.lines[index].time.is_some() {
                self.lines[index].time = None;
                return Some(index);
            }
        }
        None
    }

    pub fn last_time_before(&self, index: usize) -> Option<Duration> {
        let mut time = None;
        for line in self.lines.iter().take(index) {
            if line.time.is_some() {
                time = line.time;
            }
        }
        time
    }

    pub fn line_at(&self, time: Duration) -> Option<usize> {
        let mut current = None;
        for (index, line) in self.lines.iter().enumerate() {
            if let Some(line_time) = line.time
                && line_time <= time
            {
                current = Some(index);
            }
        }
        current
    }

    pub fn to_lrc(&self) -> String {
        let mut lrc = String::new();
        for line in &self.lines {
            if let Some(time) = line.time {
                lrc.push_str(&format!("[{}]{}\n", format_time(time), line.text));
            }
        }
        lrc
    }

    pub fn save_lrc(&self, path: &Path) -> Result<()> {
        fs::write(path, self.to_lrc()).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })
    }

    pub fn synced_count(&self) -> usize {
        let mut count = 0;
        for line in &self.lines {
            if line.time.is_some() {
                count += 1;
            }
        }
        count
    }
}

pub fn format_time(time: Duration) -> String {
    let seconds = time.as_secs();
    let hundredths = time.subsec_millis() / 10;
    format!("{:02}:{:02}.{hundredths:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lyrics: &Lyrics) -> Vec<&str> {
        let mut texts = Vec::new();
        for line in &lyrics.lines {
            texts.push(line.text.as_str());
        }
        texts
    }

    #[test]
    fn trims_lines_and_leaves_out_empty_ones() {
        let lyrics = Lyrics::from_text("  One  \n\n\tTwo\n   \n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
    }

    #[test]
    fn reads_windows_line_endings() {
        let lyrics = Lyrics::from_text("One\r\nTwo\r\n");
        assert_eq!(texts(&lyrics), ["One", "Two"]);
    }

    #[test]
    fn empty_text_has_no_lines() {
        assert!(Lyrics::from_text("").lines.is_empty());
        assert!(Lyrics::from_text("\n  \n").lines.is_empty());
    }

    #[test]
    fn stamping_gives_the_line_its_time() {
        let mut lyrics = Lyrics::from_text("One\nTwo");
        assert!(lyrics.stamp(1, Duration::from_secs(5)));
        assert_eq!(lyrics.lines[0].time, None);
        assert_eq!(lyrics.lines[1].time, Some(Duration::from_secs(5)));
        assert_eq!(lyrics.synced_count(), 1);
    }

    #[test]
    fn stamping_past_the_end_changes_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        assert!(!lyrics.stamp(1, Duration::from_secs(5)));
        assert_eq!(lyrics.synced_count(), 0);
    }

    #[test]
    fn unstamping_takes_back_the_last_time() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp(0, Duration::from_secs(1));
        lyrics.stamp(1, Duration::from_secs(2));
        assert_eq!(lyrics.unstamp_last(), Some(1));
        assert_eq!(lyrics.lines[0].time, Some(Duration::from_secs(1)));
        assert_eq!(lyrics.lines[1].time, None);
    }

    #[test]
    fn unstamping_without_times_does_nothing() {
        let mut lyrics = Lyrics::from_text("One");
        assert_eq!(lyrics.unstamp_last(), None);
        assert_eq!(Lyrics::from_text("").unstamp_last(), None);
    }

    #[test]
    fn finds_the_last_time_before_a_line() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp(0, Duration::from_secs(1));
        assert_eq!(lyrics.last_time_before(0), None);
        assert_eq!(lyrics.last_time_before(2), Some(Duration::from_secs(1)));
        assert_eq!(lyrics.last_time_before(10), Some(Duration::from_secs(1)));
    }

    #[test]
    fn formats_minutes_seconds_and_hundredths() {
        assert_eq!(format_time(Duration::ZERO), "00:00.00");
        assert_eq!(format_time(Duration::from_millis(1_234)), "00:01.23");
        assert_eq!(format_time(Duration::from_millis(75_500)), "01:15.50");
        assert_eq!(format_time(Duration::from_millis(59_999)), "00:59.99");
        assert_eq!(format_time(Duration::from_secs(3600)), "60:00.00");
    }

    #[test]
    fn finds_the_line_being_sung() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp(0, Duration::from_secs(1));
        lyrics.stamp(1, Duration::from_secs(5));
        assert_eq!(lyrics.line_at(Duration::ZERO), None);
        assert_eq!(lyrics.line_at(Duration::from_secs(1)), Some(0));
        assert_eq!(lyrics.line_at(Duration::from_secs(3)), Some(0));
        assert_eq!(lyrics.line_at(Duration::from_secs(60)), Some(1));
    }

    #[test]
    fn no_line_is_sung_in_unsynced_lyrics() {
        let lyrics = Lyrics::from_text("One\nTwo");
        assert_eq!(lyrics.line_at(Duration::from_secs(60)), None);
    }

    #[test]
    fn lrc_has_the_synced_lines_only() {
        let mut lyrics = Lyrics::from_text("One\nTwo\nThree");
        lyrics.stamp(0, Duration::from_millis(1_230));
        lyrics.stamp(2, Duration::from_millis(75_500));
        assert_eq!(lyrics.to_lrc(), "[00:01.23]One\n[01:15.50]Three\n");
    }

    #[test]
    fn lrc_of_unsynced_lyrics_is_empty() {
        assert_eq!(Lyrics::from_text("One").to_lrc(), "");
    }
}
