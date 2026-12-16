use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::lyrics::{Details, Line, Lyrics};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub audio_path: Option<PathBuf>,
    #[serde(default)]
    pub folder: Option<PathBuf>,
    pub saved: bool,
    lines: Vec<Line>,
    details: Details,
    next: usize,
}

impl Session {
    pub fn new(
        audio_path: Option<PathBuf>,
        folder: Option<PathBuf>,
        lyrics: &Lyrics,
        saved: bool,
    ) -> Session {
        Session {
            audio_path,
            folder,
            saved,
            lines: lyrics.lines.clone(),
            details: lyrics.details().clone(),
            next: lyrics.next(),
        }
    }

    pub fn into_lyrics(self) -> Lyrics {
        Lyrics::from_parts(self.lines, self.details, self.next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn brings_back_the_same_lyrics() {
        let mut lyrics = Lyrics::from_text("One\nTwo\n\nThree");
        lyrics.stamp_next(Duration::from_millis(1500));
        lyrics.set_details(Details {
            title: "Song".to_string(),
            synced_by: "Me".to_string(),
            ..Details::default()
        });

        let session = Session::new(
            Some(PathBuf::from("song.mp3")),
            Some(PathBuf::from("Music")),
            &lyrics,
            true,
        );
        let json = serde_json::to_string(&session).unwrap();
        let loaded: Session = serde_json::from_str(&json).unwrap();

        assert_eq!(loaded.audio_path, Some(PathBuf::from("song.mp3")));
        assert_eq!(loaded.folder, Some(PathBuf::from("Music")));
        assert!(loaded.saved);
        assert!(loaded.into_lyrics() == lyrics);
    }

    #[test]
    fn a_session_from_before_folders_has_none() {
        let json = r#"{"audioPath":null,"saved":true,"lines":[],"details":{"title":"","artist":"","album":"","lyricist":"","syncedBy":""},"next":0}"#;

        let loaded: Session = serde_json::from_str(json).unwrap();

        assert_eq!(loaded.folder, None);
    }
}
