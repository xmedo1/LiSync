use std::io;
use std::path::PathBuf;

use lofty::error::FileParseError;
use rodio::DeviceSinkError;
use rodio::decoder::DecoderError;
use rodio::source::SeekError;

/// Everything that can go wrong in LiSync
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not read {}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },

    #[error("could not write {}: {source}", path.display())]
    Write { path: PathBuf, source: io::Error },

    #[error("could not decode the audio: {0}")]
    Decode(#[from] DecoderError),

    #[error("could not open the sound output: {0}")]
    SoundOutput(#[from] DeviceSinkError),

    #[error("could not seek: {0}")]
    Seek(#[from] SeekError),

    #[error("could not read the tags of {}: {source}", path.display())]
    Tags {
        path: PathBuf,
        source: FileParseError,
    },

    #[error("could not change the speed: {0}")]
    Stretch(#[from] wsola::Error),

    #[error("{} is not valid settings: {source}", path.display())]
    BadSettings {
        path: PathBuf,
        source: serde_json::Error,
    },
}

pub type Result<T> = std::result::Result<T, Error>;
