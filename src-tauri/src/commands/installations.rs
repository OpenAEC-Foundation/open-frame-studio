//! The installations of this program on the computer. The user and the system
//! installer each keep their own copy, and the updater only renews the one that
//! runs: a second copy stays on its old version without anybody noticing.
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installation {
    pub version: String,
    pub folder: String,
    /// For everybody on this computer, or for this user only.
    pub all_users: bool,
    /// The copy that runs now.
    pub current: bool,
}

#[cfg(target_os = "windows")]
#[tauri::command]
pub fn list_installations() -> Vec<Installation> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
    const KEY: &str = r"Microsoft\Windows\CurrentVersion\Uninstall\Open Frame Studio";
    let running = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_string_lossy().into_owned())).unwrap_or_default();
    let mut found: Vec<Installation> = Vec::new();
    for (root, path, all_users) in [
        (CURRENT_USER, format!(r"Software\{KEY}"), false),
        (LOCAL_MACHINE, format!(r"SOFTWARE\{KEY}"), true),
        (LOCAL_MACHINE, format!(r"SOFTWARE\WOW6432Node\{KEY}"), true),
    ] {
        let Ok(key) = root.open(&path) else { continue };
        let Ok(version) = key.get_string("DisplayVersion") else { continue };
        let folder = clean_folder(&key.get_string("InstallLocation").unwrap_or_default());
        // an entry left behind by a folder that was thrown away is no installation
        if folder.is_empty() || !std::path::Path::new(&folder).is_dir() || found.iter().any(|i| same_folder(&i.folder, &folder)) {
            continue;
        }
        let current = same_folder(&folder, &running);
        found.push(Installation { version, folder, all_users, current });
    }
    found
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub fn list_installations() -> Vec<Installation> {
    Vec::new()
}

#[cfg(any(target_os = "windows", test))]
fn clean_folder(value: &str) -> String {
    value.trim().trim_matches('"').trim_end_matches('\\').to_string()
}

#[cfg(any(target_os = "windows", test))]
fn same_folder(a: &str, b: &str) -> bool {
    !a.is_empty() && clean_folder(a).eq_ignore_ascii_case(&clean_folder(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_from_the_installer_match_the_running_program() {
        assert_eq!(clean_folder("\"C:\\Apps\\Open Frame Studio\\\""), "C:\\Apps\\Open Frame Studio");
        assert!(same_folder("\"C:\\Apps\\OFS\"", "c:\\apps\\ofs"));
        assert!(!same_folder("", ""));
    }
}
