use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::json_file;

pub const DEFAULT_VOLUME: f32 = 1.0;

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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub remember_volume: bool,
    pub reopen_last_song: bool,
    pub theme: Theme,
    pub accent: Accent,
    pub title_bar: TitleBar,
    pub text_size: TextSize,
    pub waveform: WaveformLook,
    pub volume: f32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            remember_volume: true,
            reopen_last_song: false,
            theme: Theme::default(),
            accent: Accent::default(),
            title_bar: TitleBar::default(),
            text_size: TextSize::default(),
            waveform: WaveformLook::default(),
            volume: DEFAULT_VOLUME,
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
            remember_volume: false,
            reopen_last_song: true,
            theme: Theme::Dark,
            accent: Accent::Rose,
            title_bar: TitleBar::System,
            text_size: TextSize::Large,
            waveform: WaveformLook::Smooth,
            volume: 0.5,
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
        assert!(settings.theme == Theme::System);
        assert!(settings.accent == Accent::Green);
        assert!(settings.title_bar == TitleBar::Custom);
        assert!(settings.text_size == TextSize::Normal);
        assert!(settings.waveform == WaveformLook::Bars);
        assert_eq!(settings.volume, DEFAULT_VOLUME);
        let settings: Settings =
            serde_json::from_str(r#"{ "theme": "light", "fromTheFuture": true }"#).unwrap();
        assert!(settings.theme == Theme::Light);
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
