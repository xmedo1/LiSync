use std::io;
use std::path::PathBuf;

use rodio::DeviceSinkError;
use rodio::decoder::DecoderError;
use rodio::source::SeekError;

/// Everything that can go wrong in LiSync
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not open {path}: {source}", path = path.display())]
    Open { path: PathBuf, source: io::Error },

    #[error("could not decode the audio: {0}")]
    Decode(#[from] DecoderError),

    #[error("could not open the sound output: {0}")]
    SoundOutput(#[from] DeviceSinkError),

    #[error("could not seek: {0}")]
    Seek(#[from] SeekError),
}

pub type Result<T> = std::result::Result<T, Error>;
