use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::json_file;

pub const DEFAULT_VOLUME: f32 = 0.5;

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Green,
    Blue,
    Violet,
    Orange,
    Rose,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TitleBar {
    #[default]
    Custom,
    System,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    Small,
    #[default]
    Normal,
    Large,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WaveformLook {
    #[default]
    Bars,
    Peaks,
    Smooth,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SaveLocation {
    #[default]
    NextToSong,
    AskEveryTime,
}

// Which tags go at the top of the LRC file
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HeaderTags {
    pub enabled: bool,
    pub artist: bool,
    pub title: bool,
    pub album: bool,
    pub lyricist: bool,
    pub synced_by: bool,
    pub length: bool,
    pub program: bool,
}

impl Default for HeaderTags {
    fn default() -> HeaderTags {
        HeaderTags {
            enabled: true,
            artist: true,
            title: true,
            album: true,
            lyricist: true,
            synced_by: true,
            length: true,
            program: false,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Artists {
    pub separators: Vec<String>,
    pub join_with: String,
}

impl Default for Artists {
    fn default() -> Artists {
        Artists {
            separators: vec!["\\".to_string(), ";".to_string()],
            join_with: ", ".to_string(),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Syncing {
    pub reaction_ms: u32,
    pub seek_ms: u32,
    pub nudge_ms: u32,
    pub empty_lines_are_breaks: bool,
}

impl Default for Syncing {
    fn default() -> Syncing {
        Syncing {
            reaction_ms: 0,
            seek_ms: 5_000,
            nudge_ms: 100,
            empty_lines_are_breaks: true,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub language: String,
    pub remember_volume: bool,
    pub reopen_last_song: bool,
    pub check_for_updates: bool,
    pub theme: Theme,
    pub accent: Accent,
    pub title_bar: TitleBar,
    pub text_size: TextSize,
    pub waveform: WaveformLook,
    pub volume: f32,
    pub header_tags: HeaderTags,
    pub synced_by: String,
    pub artists: Artists,
    pub save_location: SaveLocation,
    pub ask_before_replacing: bool,
    pub sync: Syncing,
    pub shortcuts: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            language: "system".to_string(),
            remember_volume: true,
            reopen_last_song: false,
            check_for_updates: true,
            theme: Theme::default(),
            accent: Accent::default(),
            title_bar: TitleBar::default(),
            text_size: TextSize::default(),
            waveform: WaveformLook::default(),
            volume: DEFAULT_VOLUME,
            header_tags: HeaderTags::default(),
            synced_by: String::new(),
            artists: Artists::default(),
            save_location: SaveLocation::default(),
            ask_before_replacing: true,
            sync: Syncing::default(),
            shortcuts: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Settings> {
        Ok(json_file::load(path)?.unwrap_or_default())
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        json_file::save(path, self)
    }

    pub fn start_volume(&self) -> f32 {
        if self.remember_volume {
            self.volume
        } else {
            DEFAULT_VOLUME
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn empty_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("lisync-test-{name}"));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let folder = empty_folder("settings-missing");
        let settings = Settings::load(&folder.join("settings.json")).unwrap();
        assert!(settings == Settings::default());
    }

    #[test]
    fn saves_and_loads_the_same_settings() {
        let folder = empty_folder("settings-round-trip");
        let path = folder.join("LiSync").join("settings.json");
        let settings = Settings {
            language: "pl".to_string(),
            remember_volume: false,
            reopen_last_song: true,
            check_for_updates: false,
            theme: Theme::Dark,
            accent: Accent::Rose,
            title_bar: TitleBar::System,
            text_size: TextSize::Large,
            waveform: WaveformLook::Smooth,
            volume: 0.5,
            header_tags: HeaderTags {
                length: false,
                program: true,
                ..HeaderTags::default()
            },
            synced_by: "Me".to_string(),
            artists: Artists {
                separators: vec!["/".to_string()],
                join_with: " & ".to_string(),
            },
            save_location: SaveLocation::AskEveryTime,
            ask_before_replacing: false,
            sync: Syncing {
                reaction_ms: 120,
                seek_ms: 3_000,
                nudge_ms: 50,
                empty_lines_are_breaks: false,
            },
            shortcuts: BTreeMap::from([("stamp".to_string(), "Ctrl+Enter".to_string())]),
        };

        settings.save(&path).unwrap();
        let loaded = Settings::load(&path);
        fs::remove_dir_all(&folder).unwrap();

        assert!(loaded.unwrap() == settings);
    }

    #[test]
    fn missing_and_unknown_settings_are_fine() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.remember_volume);
        assert!(!settings.reopen_last_song);
        assert!(settings.check_for_updates);
        assert!(settings.theme == Theme::System);
        assert!(settings.accent == Accent::Green);
        assert!(settings.title_bar == TitleBar::Custom);
        assert!(settings.text_size == TextSize::Normal);
        assert!(settings.waveform == WaveformLook::Bars);
        assert_eq!(settings.volume, DEFAULT_VOLUME);
        assert!(settings.header_tags == HeaderTags::default());
        assert!(settings.synced_by.is_empty());
        assert!(settings.artists == Artists::default());
        assert!(settings.save_location == SaveLocation::NextToSong);
        assert!(settings.ask_before_replacing);
        assert!(settings.sync == Syncing::default());
        assert!(settings.shortcuts.is_empty());
        let settings: Settings =
            serde_json::from_str(r#"{ "theme": "light", "fromTheFuture": true }"#).unwrap();
        assert!(settings.theme == Theme::Light);
        let settings: Settings =
            serde_json::from_str(r#"{ "headerTags": { "program": true } }"#).unwrap();
        assert!(settings.header_tags.enabled);
        assert!(settings.header_tags.program);
    }

    #[test]
    fn the_volume_is_kept_only_when_remembered() {
        let mut settings = Settings {
            volume: 0.3,
            ..Settings::default()
        };
        assert_eq!(settings.start_volume(), 0.3);

        settings.remember_volume = false;
        assert_eq!(settings.start_volume(), DEFAULT_VOLUME);
    }
}
