use std::fs;
use std::path::PathBuf;

const APP_DIR: &str = "deepseek-chat";

/// Persistent, on-disk storage. `~/.local/share/deepseek-chat`.
pub fn persistent_dir() -> PathBuf {
    let mut path = dirs::data_dir().expect("no XDG data dir");
    path.push(APP_DIR);
    fs::create_dir_all(&path).expect("mkdir persistent");
    path
}

/// Runtime, tmpfs-backed storage. `$XDG_RUNTIME_DIR/deepseek-chat`.
/// Falls back to `/dev/shm` if `XDG_RUNTIME_DIR` is unset (non-systemd).
pub fn runtime_dir() -> PathBuf {
    let base = dirs::runtime_dir().unwrap_or_else(|| PathBuf::from("/dev/shm"));
    let mut path = base;
    path.push(APP_DIR);
    fs::create_dir_all(&path).expect("mkdir runtime");
    path
}
