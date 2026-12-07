use std::borrow::Cow;
use std::path::Path;

use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::*;

use crate::error::{Error, Result};

// What the song's file says about the song
#[derive(Default)]
pub struct Tags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub cover: Option<Cover>,
}

pub struct Cover {
    pub mime_type: String,
    pub data: Vec<u8>,
}

pub fn read_tags(path: &Path) -> Result<Tags> {
    let file = lofty::read_from_path(path).map_err(|source| Error::Tags {
        path: path.to_path_buf(),
        source,
    })?;
    // An MP3 can have an old and a new tag; the main one is the one players read first
    let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) else {
        return Ok(Tags::default());
    };
    Ok(Tags {
        title: text(tag.title()),
        artist: text(tag.artist()),
        album: text(tag.album()),
        cover: front_cover(tag.pictures()),
    })
}

fn text(value: Option<Cow<'_, str>>) -> Option<String> {
    let value = value?;
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

// The front cover, or the first picture when none is marked as the front
fn front_cover(pictures: &[Picture]) -> Option<Cover> {
    let picture = pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;
    // Without a type, the window still recognizes the picture from its first bytes
    let mime_type = picture.mime_type().map_or("image/jpeg", MimeType::as_str);
    Some(Cover {
        mime_type: mime_type.to_string(),
        data: picture.data().to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lofty::config::WriteOptions;
    use lofty::tag::{Tag, TagType};
    use std::fs;
    use std::path::PathBuf;

    // A WAV file with two silent samples and no tags
    fn silent_wav(name: &str) -> PathBuf {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&40u32.to_le_bytes()); // size of everything after this
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes()); // size of the format part
        wav.extend_from_slice(&1u16.to_le_bytes()); // plain PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&8000u32.to_le_bytes()); // samples per second
        wav.extend_from_slice(&16000u32.to_le_bytes()); // bytes per second
        wav.extend_from_slice(&2u16.to_le_bytes()); // bytes per sample
        wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&4u32.to_le_bytes()); // size of the samples
        wav.extend_from_slice(&[0, 0, 0, 0]);
        let path = std::env::temp_dir().join(name);
        fs::write(&path, wav).unwrap();
        path
    }

    #[test]
    fn reads_the_title_artist_album_and_cover() {
        let path = silent_wav("lisync-test-tags.wav");
        let mut tag = Tag::new(TagType::Id3v2);
        tag.set_title(String::from("  Morning Station "));
        tag.set_artist(String::from("Somebody"));
        tag.set_album(String::new());
        tag.push_picture(
            Picture::unchecked(vec![1, 2, 3])
                .pic_type(PictureType::Other)
                .build(),
        );
        let cover = Picture::unchecked(vec![4, 5, 6])
            .pic_type(PictureType::CoverFront)
            .mime_type(MimeType::Png)
            .build();
        tag.push_picture(cover);
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let tags = read_tags(&path);
        fs::remove_file(&path).unwrap();
        let tags = tags.unwrap();
        assert_eq!(tags.title.as_deref(), Some("Morning Station"));
        assert_eq!(tags.artist.as_deref(), Some("Somebody"));
        assert_eq!(tags.album, None);
        let cover = tags.cover.unwrap();
        assert_eq!(cover.mime_type, "image/png");
        assert_eq!(cover.data, [4, 5, 6]);
    }

    #[test]
    fn a_file_without_tags_has_empty_tags() {
        let path = silent_wav("lisync-test-no-tags.wav");
        let tags = read_tags(&path);
        fs::remove_file(&path).unwrap();
        let tags = tags.unwrap();
        assert_eq!(tags.title, None);
        assert!(tags.cover.is_none());
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let path = std::env::temp_dir().join("lisync-test-missing.mp3");
        assert!(read_tags(&path).is_err());
    }
}
