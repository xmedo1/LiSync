use std::borrow::Cow;
use std::fs;
use std::path::Path;
use std::time::Duration;

use lofty::file::FileType;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::*;
use lofty::tag::Tag;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::settings::Artists;

// What the song's file says about the song
#[derive(Default)]
pub struct Tags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub lyricist: Option<String>,
    pub length: Option<Duration>,
    pub cover: Option<Cover>,
    pub file: FileInfo,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    pub format: &'static str,
    pub size: Option<u64>,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate_hz: Option<u32>,
    pub bit_depth: Option<u8>,
    pub channels: Option<u8>,
}

pub struct Cover {
    pub mime_type: String,
    pub data: Vec<u8>,
}

pub fn read_tags(path: &Path, artists: &Artists) -> Result<Tags> {
    let file = lofty::read_from_path(path).map_err(|source| Error::Tags {
        path: path.to_path_buf(),
        source,
    })?;
    let duration = file.properties().duration();
    let length = if duration.is_zero() {
        None
    } else {
        Some(duration)
    };
    let cover = front_cover(file.tags());
    let properties = file.properties();
    let info = FileInfo {
        format: format_name(file.file_type()),
        size: fs::metadata(path).ok().map(|metadata| metadata.len()),
        bitrate_kbps: properties.audio_bitrate().or(properties.overall_bitrate()),
        sample_rate_hz: properties.sample_rate(),
        bit_depth: properties.bit_depth(),
        channels: properties.channels(),
    };
    // An MP3 can have an old and a new tag; the main one is the one players read first
    let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) else {
        return Ok(Tags {
            length,
            cover,
            file: info,
            ..Tags::default()
        });
    };
    Ok(Tags {
        title: text(tag.title()),
        artist: artist_names(tag, artists),
        album: text(tag.album()),
        lyricist: join_names(tag.get_strings(ItemKey::Lyricist), artists),
        length,
        cover,
        file: info,
    })
}

fn format_name(file_type: FileType) -> &'static str {
    match file_type {
        FileType::Mpeg => "MP3",
        FileType::Flac => "FLAC",
        FileType::Vorbis => "OGG",
        FileType::Wav => "WAV",
        FileType::Mp4 => "M4A",
        _ => "",
    }
}

fn text(value: Option<Cow<'_, str>>) -> Option<String> {
    let value = value?;
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    Some(value.to_string())
}

fn artist_names(tag: &Tag, artists: &Artists) -> Option<String> {
    join_names(tag.get_strings(ItemKey::TrackArtist), artists)
        .or_else(|| join_names(tag.get_strings(ItemKey::AlbumArtist), artists))
}

fn join_names<'a>(values: impl Iterator<Item = &'a str>, artists: &Artists) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for value in values {
        let mut value = value.to_string();
        for separator in &artists.separators {
            if !separator.is_empty() {
                value = value.replace(separator.as_str(), "\0");
            }
        }
        for name in value.split('\0') {
            let name = name.trim();
            if !name.is_empty() && !names.iter().any(|known| known == name) {
                names.push(name.to_string());
            }
        }
    }
    if names.is_empty() {
        None
    } else {
        Some(names.join(&artists.join_with))
    }
}

// The front cover from any of the tags, or the first picture when none is marked as the front
fn front_cover(tags: &[Tag]) -> Option<Cover> {
    let mut pictures: Vec<&Picture> = Vec::new();
    for tag in tags {
        pictures.extend(tag.pictures());
    }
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
    use lofty::tag::TagType;
    use std::path::PathBuf;

    // A WAV file with a second of mono silence and no tags
    fn silent_wav(name: &str) -> PathBuf {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&16_036u32.to_le_bytes()); // size of everything after this
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes()); // size of the format part
        wav.extend_from_slice(&1u16.to_le_bytes()); // plain PCM
        wav.extend_from_slice(&1u16.to_le_bytes()); // mono
        wav.extend_from_slice(&8000u32.to_le_bytes()); // samples per second
        wav.extend_from_slice(&16000u32.to_le_bytes()); // bytes per second
        wav.extend_from_slice(&2u16.to_le_bytes()); // bytes per sample
        wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&16_000u32.to_le_bytes()); // size of the samples
        wav.resize(wav.len() + 16_000, 0);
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

        let tags = read_tags(&path, &Artists::default());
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
    fn reads_every_artist_and_the_lyricist() {
        let path = silent_wav("lisync-test-artists.wav");
        let mut tag = Tag::new(TagType::Id3v2);
        tag.set_artist(String::from("Main\\\\Feat 1;Feat 2"));
        tag.insert_text(ItemKey::Lyricist, String::from("Writer"));
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let tags = read_tags(&path, &Artists::default());
        fs::remove_file(&path).unwrap();
        let tags = tags.unwrap();
        assert_eq!(tags.artist.as_deref(), Some("Main, Feat 1, Feat 2"));
        assert_eq!(tags.lyricist.as_deref(), Some("Writer"));
    }

    #[test]
    fn the_album_artist_is_used_when_the_track_has_none() {
        let path = silent_wav("lisync-test-album-artist.wav");
        let mut tag = Tag::new(TagType::Id3v2);
        tag.insert_text(ItemKey::AlbumArtist, String::from("Band"));
        tag.save_to_path(&path, WriteOptions::default()).unwrap();

        let tags = read_tags(&path, &Artists::default());
        fs::remove_file(&path).unwrap();
        assert_eq!(tags.unwrap().artist.as_deref(), Some("Band"));
    }

    #[test]
    fn joins_names_from_any_separator_once_each() {
        let values = ["Main\\\\Feat 1", "Feat 2; Feat 3", "Feat 4\0Main"];
        assert_eq!(
            join_names(values.into_iter(), &Artists::default()).as_deref(),
            Some("Main, Feat 1, Feat 2, Feat 3, Feat 4")
        );
        let names = join_names(["AC/DC"].into_iter(), &Artists::default());
        assert_eq!(names.as_deref(), Some("AC/DC"));
        let names = join_names(["", "  ", ";"].into_iter(), &Artists::default());
        assert_eq!(names, None);
    }

    #[test]
    fn uses_the_chosen_separators_and_joiner() {
        let artists = Artists {
            separators: vec![" feat. ".to_string(), "/".to_string(), String::new()],
            join_with: " & ".to_string(),
        };
        let names = join_names(["Main feat. Guest/Other"].into_iter(), &artists);
        assert_eq!(names.as_deref(), Some("Main & Guest & Other"));
    }

    #[test]
    fn a_file_without_tags_has_only_its_length() {
        let path = silent_wav("lisync-test-no-tags.wav");
        let tags = read_tags(&path, &Artists::default());
        fs::remove_file(&path).unwrap();
        let tags = tags.unwrap();
        assert_eq!(tags.title, None);
        assert!(tags.cover.is_none());
        assert_eq!(tags.length, Some(Duration::from_secs(1)));
    }

    #[test]
    fn reads_how_the_sound_is_stored() {
        let path = silent_wav("lisync-test-file-info.wav");
        let tags = read_tags(&path, &Artists::default());
        fs::remove_file(&path).unwrap();
        let file = tags.unwrap().file;
        assert_eq!(file.format, "WAV");
        assert_eq!(file.size, Some(16_044));
        assert_eq!(file.sample_rate_hz, Some(8000));
        assert_eq!(file.bit_depth, Some(16));
        assert_eq!(file.channels, Some(1));
    }

    #[test]
    fn a_missing_file_is_an_error() {
        let path = std::env::temp_dir().join("lisync-test-missing.mp3");
        assert!(read_tags(&path, &Artists::default()).is_err());
    }
}
