use std::fs;
use std::path::Path;

use crate::error::{Error, Result};

pub fn save(path: &Path, text: &str) -> Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let written = fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if let Err(source) = written {
        let _ = fs::remove_file(&temporary);
        return Err(Error::Write {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_folder(name: &str) -> std::path::PathBuf {
        let folder = std::env::temp_dir().join(format!("lisync-test-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn replaces_the_file_and_leaves_no_copy() {
        let folder = empty_folder("text-replace");
        let path = folder.join("song.lrc");
        fs::write(&path, "old").unwrap();

        save(&path, "new").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        let copy_left = folder.join("song.lrc.tmp").exists();
        fs::remove_dir_all(&folder).unwrap();

        assert_eq!(text, "new");
        assert!(!copy_left);
    }

    #[test]
    fn a_failed_save_leaves_no_copy() {
        let folder = empty_folder("text-fail");
        let path = folder.join("song.lrc");
        fs::create_dir(&path).unwrap();

        let result = save(&path, "new");
        let copy_left = folder.join("song.lrc.tmp").exists();
        fs::remove_dir_all(&folder).unwrap();

        assert!(matches!(result, Err(Error::Write { .. })));
        assert!(!copy_left);
    }
}
