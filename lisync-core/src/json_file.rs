use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{Error, Result};

pub fn load<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(Error::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let value = serde_json::from_str(&text).map_err(|source| Error::BadJson {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(Some(value))
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let write_error = |source| Error::Write {
        path: path.to_path_buf(),
        source,
    };
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(write_error)?;
    }
    let json = serde_json::to_string_pretty(value).map_err(|source| Error::BadJson {
        path: path.to_path_buf(),
        source,
    })?;
    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json).map_err(write_error)?;
    fs::rename(&temporary, path).map_err(write_error)
}

pub fn delete(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(source) if source.kind() != ErrorKind::NotFound => Err(Error::Write {
            path: path.to_path_buf(),
            source,
        }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn empty_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("lisync-test-{name}"));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_missing_file_is_none() {
        let folder = empty_folder("json-missing");
        let loaded: Option<Vec<u32>> = load(&folder.join("file.json")).unwrap();
        assert!(loaded.is_none());
    }

    #[test]
    fn saves_and_loads_the_same_value() {
        let folder = empty_folder("json-round-trip");
        let path = folder.join("inner").join("file.json");

        save(&path, &vec![1, 2, 3]).unwrap();
        let loaded: Option<Vec<u32>> = load(&path).unwrap();
        fs::remove_dir_all(&folder).unwrap();

        assert_eq!(loaded, Some(vec![1, 2, 3]));
    }

    #[test]
    fn a_damaged_file_is_an_error() {
        let folder = empty_folder("json-damaged");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("file.json");
        fs::write(&path, "{ this is not json").unwrap();

        let result: Result<Option<Vec<u32>>> = load(&path);
        fs::remove_dir_all(&folder).unwrap();

        assert!(matches!(result, Err(Error::BadJson { .. })));
    }

    #[test]
    fn deleting_removes_the_file_and_a_missing_one_is_fine() {
        let folder = empty_folder("json-delete");
        let path = folder.join("file.json");
        save(&path, &true).unwrap();

        delete(&path).unwrap();
        assert!(!path.exists());
        delete(&path).unwrap();

        fs::remove_dir_all(&folder).unwrap();
    }
}
