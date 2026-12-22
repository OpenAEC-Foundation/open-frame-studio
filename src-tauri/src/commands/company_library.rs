//! The library a company shares: one JSON file in a shared folder that every
//! computer reads and adds to. What is merged is decided in the app; here only
//! the file is guarded, so two computers never write over each other.
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const SCHEMA: &str = "ofs-bedrijfsbibliotheek/1";
const MAX_BYTES: u64 = 20 * 1024 * 1024;
/// A lock older than this was left behind by a computer that stopped.
const STALE: Duration = Duration::from_secs(60);
/// Answer when another computer wrote in the meantime: read again and merge.
const CHANGED: &str = "bibliotheek_gewijzigd";

fn library_path(path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path);
    if !path.is_absolute() || !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        return Err("Kies een .json-bestand met een volledig pad".into());
    }
    Ok(path)
}

fn revision(text: &str) -> Result<u64, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("De bedrijfsbibliotheek is onleesbaar: {e}"))?;
    if value["schema"] != SCHEMA {
        return Err("Dit bestand is geen OFS-bedrijfsbibliotheek".into());
    }
    value["rev"].as_u64().ok_or_else(|| "De bedrijfsbibliotheek heeft geen revisienummer".into())
}

/// The file as it is; `None` when there is none yet.
fn read(path: &Path) -> Result<Option<String>, String> {
    let size = match std::fs::metadata(path) {
        Ok(meta) => meta.len(),
        // an unreachable share is an error, an absent file in a folder is not
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && path.parent().is_some_and(Path::is_dir) => return Ok(None),
        Err(e) => return Err(format!("De bedrijfsbibliotheek is niet bereikbaar: {e}")),
    };
    if size > MAX_BYTES {
        return Err("De bedrijfsbibliotheek is groter dan 20 MB".into());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("De bedrijfsbibliotheek is niet te lezen: {e}"))?;
    revision(&text)?;
    Ok(Some(text))
}

struct Lock(PathBuf);

impl Lock {
    fn take(path: &Path) -> Result<Self, String> {
        let lock = path.with_extension("json.lock");
        for _ in 0..20 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&lock) {
                Ok(_) => return Ok(Self(lock)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let old = std::fs::metadata(&lock).and_then(|m| m.modified()).ok()
                        .and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age > STALE);
                    if old {
                        let _ = std::fs::remove_file(&lock);
                    } else {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
                Err(e) => return Err(format!("In deze map kan niet worden geschreven: {e}")),
            }
        }
        Err("Een andere computer schrijft in de bedrijfsbibliotheek. Probeer het zo weer.".into())
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Writes when the file still has the revision the caller merged with.
fn write(path: &Path, text: &str, expected: Option<u64>) -> Result<(), String> {
    if text.len() as u64 > MAX_BYTES {
        return Err("De bedrijfsbibliotheek wordt groter dan 20 MB".into());
    }
    let next = revision(text)?;
    if expected.is_some_and(|e| next <= e) {
        return Err("De bedrijfsbibliotheek krijgt geen nieuw revisienummer".into());
    }
    let _lock = Lock::take(path)?;
    let current = read(path)?.map(|t| revision(&t)).transpose()?;
    if current != expected {
        return Err(CHANGED.into());
    }
    super::project::write_project_file(path, text.as_bytes())
}

#[tauri::command]
pub fn read_company_library(path: String) -> Result<Option<String>, String> {
    read(&library_path(&path)?)
}

#[tauri::command]
pub fn write_company_library(path: String, json: String, expected: Option<u64>) -> Result<(), String> {
    write(&library_path(&path)?, &json, expected)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(rev: u64) -> String {
        format!(r#"{{"schema":"{SCHEMA}","rev":{rev},"items":{{}}}}"#)
    }

    #[test]
    fn a_second_computer_never_writes_over_the_first() {
        let dir = std::env::temp_dir().join(format!("ofs-bibliotheek-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("bibliotheek.json");
        assert_eq!(read(&path).unwrap(), None);
        write(&path, &file(1), None).unwrap();
        // both start from revision 1
        write(&path, &file(2), Some(1)).unwrap();
        assert_eq!(write(&path, &file(2), Some(1)).unwrap_err(), CHANGED);
        assert_eq!(write(&path, &file(5), None).unwrap_err(), CHANGED);
        assert_eq!(revision(&read(&path).unwrap().unwrap()).unwrap(), 2);
        assert!(!path.with_extension("json.lock").exists());
        // someone else's file is left alone
        std::fs::write(&path, "{}").unwrap();
        assert!(write(&path, &file(3), Some(2)).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}");
        assert!(library_path("bibliotheek.json").is_err() && library_path("C:/x/geheim.txt").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(read(&path).is_err(), "a share that is away is not an empty library");
    }
}
