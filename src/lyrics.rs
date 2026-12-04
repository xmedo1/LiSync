use std::fs;
use std::path::Path;

use crate::error::{Error, Result};

pub struct Line {
    pub text: String,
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
}
