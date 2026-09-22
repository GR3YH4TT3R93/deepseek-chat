use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::crypto::{KEY_LEN, decrypt_to, encrypt_to};

/// Owns the plaintext↔ciphertext lifecycle for the WebKit cookie store.
///
/// Plaintext cookies live at `runtime_cookies` (tmpfs).
/// Ciphertext cookies live at `persistent_cookies` (disk).
pub struct Session {
    pub persistent_cookies: PathBuf,
    pub runtime_cookies: PathBuf,
    pub runtime_dir: PathBuf,
    key: [u8; KEY_LEN],
}

impl Session {
    pub fn new(persistent_dir: PathBuf, runtime_dir: PathBuf, key: [u8; KEY_LEN]) -> Self {
        let persistent_cookies = persistent_dir.join("cookies");
        let runtime_cookies = runtime_dir.join("cookies");
        Self {
            persistent_cookies,
            runtime_cookies,
            runtime_dir,
            key,
        }
    }

    /// Decrypt persistent → tmpfs, or clear any stale tmpfs copy.
    ///
    /// Returns `Err` on decryption failure so the caller can decide policy
    /// (the current policy is: treat as "no session" and clear both copies).
    pub fn restore(&self) -> Result<(), Box<dyn Error>> {
        if self.persistent_cookies.exists() {
            decrypt_to(&self.persistent_cookies, &self.runtime_cookies, &self.key)?;
            println!("Decrypted cookies into tmpfs.");
        } else {
            // No persistent state: make sure no stale tmpfs file is lying
            // around from a previous run that crashed before encrypting.
            let _ = fs::remove_file(&self.runtime_cookies);
        }
        Ok(())
    }

    /// Encrypt tmpfs → persistent, then best-effort wipe the plaintext copy.
    pub fn persist(&self) -> Result<(), Box<dyn Error>> {
        if !self.runtime_cookies.exists() {
            println!("No cookies to encrypt.");
            return Ok(());
        }
        encrypt_to(&self.runtime_cookies, &self.persistent_cookies, &self.key)?;
        println!("Cookies encrypted to persistent storage.");
        // Best-effort: even if this fails, tmpfs is wiped on reboot.
        let _ = fs::remove_file(&self.runtime_cookies);
        Ok(())
    }

    /// Remove both plaintext and ciphertext copies.
    pub fn clear(&self) -> std::io::Result<()> {
        let _ = fs::remove_file(&self.persistent_cookies);
        let _ = fs::remove_file(&self.runtime_cookies);
        Ok(())
    }

    pub fn runtime_dir(&self) -> &Path {
        &self.runtime_dir
    }
}
