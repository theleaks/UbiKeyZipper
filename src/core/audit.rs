use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::SystemTime;

fn log_path() -> PathBuf {
    if cfg!(target_os = "windows") {
        std::env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("UbiKeyZipper")
            .join("audit.log")
    } else {
        std::env::var("HOME")
            .map(|h| PathBuf::from(h).join(".local/share/ubikeyzipper/audit.log"))
            .unwrap_or_else(|_| PathBuf::from("audit.log"))
    }
}

fn timestamp() -> String {
    let dur = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs();
    let days = secs / 86400;
    let time_of_day = secs % 86400;
    let hours = time_of_day / 3600;
    let minutes = (time_of_day % 3600) / 60;
    let seconds = time_of_day % 60;
    format!("day-{} {:02}:{:02}:{:02}UTC", days, hours, minutes, seconds)
}

pub fn log_event(event: &str, details: &str) {
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let line = format!("[{}] {} — {}\n", timestamp(), event, details);

    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = file.write_all(line.as_bytes());
    }
}

pub fn log_path_display() -> String {
    log_path().display().to_string()
}
