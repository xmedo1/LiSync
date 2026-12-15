use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{Error, Result};
use crate::lyrics::Lyrics;

pub const AUDIO_EXTENSIONS: [&str; 5] = ["mp3", "flac", "ogg", "wav", "m4a"];

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Status {
    NoLyrics,
    Partly { synced: usize, total: usize },
    Done,
}

#[derive(Debug, Serialize)]
pub struct Song {
    pub path: PathBuf,
    pub name: String,
    pub status: Status,
    pub lrc: bool,
    pub txt: bool,
}

#[derive(Debug, Serialize)]
pub struct Folder {
    pub path: PathBuf,
    pub name: String,
    pub folders: Vec<Folder>,
    pub songs: Vec<Song>,
    pub done: usize,
    pub total: usize,
}

pub fn scan(root: &Path) -> Result<Folder> {
    let entries = fs::read_dir(root).map_err(|source| Error::Read {
        path: root.to_path_buf(),
        source,
    })?;
    Ok(read_folder(root, entries))
}

pub fn song(path: PathBuf) -> Song {
    let name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    Song {
        name,
        status: status(&path),
        lrc: path.with_extension("lrc").is_file(),
        txt: path.with_extension("txt").is_file(),
        path,
    }
}

fn status(song: &Path) -> Status {
    let Ok(lyrics) = Lyrics::load(&song.with_extension("lrc")) else {
        return Status::NoLyrics;
    };
    let total = lyrics.lines.iter().filter(|line| !line.is_break()).count();
    let synced = total - lyrics.lines_without_time();
    if total == 0 {
        Status::NoLyrics
    } else if synced == total {
        Status::Done
    } else {
        Status::Partly { synced, total }
    }
}

fn read_folder(path: &Path, entries: fs::ReadDir) -> Folder {
    let mut folders = Vec::new();
    let mut songs = Vec::new();
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if let Some(folder) = subfolder(&entry.path()) {
                folders.push(folder);
            }
        } else if kind.is_file() && is_audio(&entry.path()) {
            songs.push(song(entry.path()));
        }
    }
    folders.sort_by(|a, b| by_name(&a.name, &b.name));
    songs.sort_by(|a, b| by_name(&a.name, &b.name));

    let done_here = songs
        .iter()
        .filter(|song| song.status == Status::Done)
        .count();
    let done = done_here + folders.iter().map(|folder| folder.done).sum::<usize>();
    let total = songs.len() + folders.iter().map(|folder| folder.total).sum::<usize>();
    Folder {
        path: path.to_path_buf(),
        name: folder_name(path),
        folders,
        songs,
        done,
        total,
    }
}

// A subfolder that can't be read or has no songs is left out instead of failing the whole scan
fn subfolder(path: &Path) -> Option<Folder> {
    let entries = fs::read_dir(path).ok()?;
    let folder = read_folder(path, entries);
    (folder.total > 0).then_some(folder)
}

fn is_audio(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        AUDIO_EXTENSIONS
            .iter()
            .any(|audio| extension.eq_ignore_ascii_case(audio))
    })
}

fn folder_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("lisync-test-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn add(folder: &Path, file: &str, text: &str) {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn names(folder: &Folder) -> (Vec<&str>, Vec<&str>) {
        let folders = folder.folders.iter().map(|f| f.name.as_str()).collect();
        let songs = folder.songs.iter().map(|s| s.name.as_str()).collect();
        (folders, songs)
    }

    #[test]
    fn lists_folders_then_songs_by_name() {
        let root = empty_folder("library-sorted");
        add(&root, "b.mp3", "");
        add(&root, "A.FLAC", "");
        add(&root, "notes.txt", "");
        add(&root, "cover.jpg", "");
        add(&root, "Zeta/x.ogg", "");
        add(&root, "alpha/y.wav", "");

        let folder = scan(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(names(&folder), (vec!["alpha", "Zeta"], vec!["A", "b"]));
        assert_eq!(folder.name, "lisync-test-library-sorted");
    }

    #[test]
    fn leaves_out_hidden_files_and_folders_without_songs() {
        let root = empty_folder("library-hidden");
        add(&root, ".secret.mp3", "");
        add(&root, ".hidden/a.mp3", "");
        add(&root, "images/cover.jpg", "");
        fs::create_dir(root.join("empty")).unwrap();

        let folder = scan(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert!(folder.folders.is_empty());
        assert!(folder.songs.is_empty());
        assert_eq!(folder.total, 0);
    }

    #[test]
    fn reads_the_status_from_the_lrc_next_to_the_song() {
        let root = empty_folder("library-status");
        add(&root, "none.mp3", "");
        add(&root, "part.mp3", "");
        add(&root, "part.lrc", "[00:01.00]One\nTwo\n\nThree\n");
        add(&root, "done.mp3", "");
        add(
            &root,
            "done.lrc",
            "[ti:Done]\n[00:01.00]One\n[00:02.00]\n[00:03.00]Two\n",
        );
        add(&root, "empty.mp3", "");
        add(&root, "empty.lrc", "");
        add(&root, "text.mp3", "");
        add(&root, "text.txt", "One\nTwo\n");

        let folder = scan(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();
        let song = |name: &str| folder.songs.iter().find(|song| song.name == name).unwrap();

        assert_eq!(song("none").status, Status::NoLyrics);
        assert!(!song("none").lrc && !song("none").txt);
        assert_eq!(
            song("part").status,
            Status::Partly {
                synced: 1,
                total: 3
            }
        );
        assert_eq!(song("done").status, Status::Done);
        assert_eq!(song("empty").status, Status::NoLyrics);
        assert!(song("empty").lrc);
        assert_eq!(song("text").status, Status::NoLyrics);
        assert!(song("text").txt);
    }

    #[test]
    fn counts_done_songs_in_every_subfolder() {
        let root = empty_folder("library-counts");
        add(&root, "a.mp3", "");
        add(&root, "a.lrc", "[00:01.00]One\n");
        add(&root, "album/b.mp3", "");
        add(&root, "album/c.mp3", "");
        add(&root, "album/c.lrc", "[00:01.00]One\n");

        let folder = scan(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!((folder.done, folder.total), (2, 3));
        assert_eq!((folder.folders[0].done, folder.folders[0].total), (1, 2));
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_links() {
        let root = empty_folder("library-links");
        add(&root, "a.mp3", "");
        std::os::unix::fs::symlink(&root, root.join("loop")).unwrap();
        std::os::unix::fs::symlink(root.join("a.mp3"), root.join("link.mp3")).unwrap();

        let folder = scan(&root).unwrap();
        fs::remove_dir_all(&root).unwrap();

        assert_eq!(folder.total, 1);
        assert!(folder.folders.is_empty());
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let root = std::env::temp_dir().join("lisync-test-library-missing");

        let result = scan(&root);

        assert!(matches!(result, Err(Error::Read { .. })));
    }

    #[test]
    fn the_status_is_sent_with_its_kind() {
        let json = serde_json::to_string(&Status::Partly {
            synced: 1,
            total: 3,
        })
        .unwrap();

        assert_eq!(json, r#"{"kind":"partly","synced":1,"total":3}"#);
    }
}
