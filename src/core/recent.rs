use std::fs;
use std::path::PathBuf;

const MAX_RECENT: usize = 10;

fn recent_file_path() -> PathBuf {
    if cfg!(target_os = "windows") {
        std::env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("UbiKeyZipper")
            .join("recent.txt")
    } else {
        std::env::var("HOME")
            .map(|h| PathBuf::from(h).join(".local/share/ubikeyzipper/recent.txt"))
            .unwrap_or_else(|_| PathBuf::from("recent.txt"))
    }
}

pub fn load_recent() -> Vec<String> {
    let path = recent_file_path();
    fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect()
}

pub fn add_recent(entry: &str) {
    let path = recent_file_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let mut items = load_recent();
    // Remove if already exists (to move to top)
    items.retain(|i| i != entry);
    items.insert(0, entry.to_string());
    items.truncate(MAX_RECENT);

    let content = items.join("\n");
    let _ = fs::write(&path, content);
}
