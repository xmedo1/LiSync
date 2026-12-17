use std::fmt::Display;
use std::io;
use std::path::Path;

use lisync_core::error::Error;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AppError {
    FileNotFound { path: String },
    NoPermission { path: String },
    CantRead { path: String, detail: String },
    CantWrite { path: String, detail: String },
    UnsupportedAudio { detail: String },
    NoSoundOutput { detail: String },
    Damaged { path: String, detail: String },
    BadSession { detail: String },
    NoAudioFile,
    NoConnection { site: String, detail: String },
    ServerError { site: String, status: u16 },
    Unexpected { detail: String },
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn unexpected(error: impl Display) -> Self {
        Self::Unexpected {
            detail: error.to_string(),
        }
    }

    pub fn online(site: &str, error: ureq::Error) -> Self {
        let site = site.to_string();
        match error {
            ureq::Error::StatusCode(status) => Self::ServerError { site, status },
            error => Self::NoConnection {
                site,
                detail: error.to_string(),
            },
        }
    }

    fn from_io(path: &Path, source: &io::Error, writing: bool) -> Self {
        let path = path.display().to_string();
        match source.kind() {
            io::ErrorKind::NotFound => Self::FileNotFound { path },
            io::ErrorKind::PermissionDenied => Self::NoPermission { path },
            _ if writing => Self::CantWrite {
                path,
                detail: source.to_string(),
            },
            _ => Self::CantRead {
                path,
                detail: source.to_string(),
            },
        }
    }
}

// Lets `?` turn an error from lisync-core into an `AppError`
impl From<Error> for AppError {
    fn from(error: Error) -> Self {
        match error {
            Error::Read { path, source } => Self::from_io(&path, &source, false),
            Error::Write { path, source } => Self::from_io(&path, &source, true),
            Error::Decode(source) => Self::UnsupportedAudio {
                detail: source.to_string(),
            },
            Error::SoundOutput(source) => Self::NoSoundOutput {
                detail: source.to_string(),
            },
            Error::Tags { path, source } => Self::CantRead {
                path: path.display().to_string(),
                detail: source.to_string(),
            },
            Error::BadJson { path, source } => Self::Damaged {
                path: path.display().to_string(),
                detail: source.to_string(),
            },
            Error::Seek(source) => Self::unexpected(source),
        }
    }
}

impl From<tauri::Error> for AppError {
    fn from(error: tauri::Error) -> Self {
        Self::unexpected(error)
    }
}
