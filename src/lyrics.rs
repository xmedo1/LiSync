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
}
