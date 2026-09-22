use std::fs;
use std::io::Write;
use std::path::Path;

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit},
};
use rand::RngExt;

pub const KEY_LEN: usize = 32;
pub const NONCE_LEN: usize = 12;

/// Atomically write `data` to `dst` via `<dst>.tmp` + fsync + rename.
///
/// A crash during this sequence either leaves the old `dst` intact or the
/// new `dst` fully written — never a partial file.
pub fn atomic_write(dst: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = dst.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, dst)?;
    Ok(())
}

/// AES-256-GCM. Output layout: `[12-byte nonce][ciphertext + 16-byte tag]`.
pub fn encrypt_to(
    src: &Path,
    dst: &Path,
    key: &[u8; KEY_LEN],
) -> Result<(), Box<dyn std::error::Error>> {
    let plaintext = fs::read(src)?;
    let cipher = Aes256Gcm::new_from_slice(key)?;

    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::rng().fill(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);

    let ciphertext = cipher.encrypt(&nonce, plaintext.as_ref())?;

    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);

    atomic_write(dst, &out)?;
    Ok(())
}

pub fn decrypt_to(
    src: &Path,
    dst: &Path,
    key: &[u8; KEY_LEN],
) -> Result<(), Box<dyn std::error::Error>> {
    let blob = fs::read(src)?;
    if blob.len() < NONCE_LEN {
        return Err("Ciphertext too short to contain a nonce".into());
    }
    let (nonce_bytes, ciphertext) = blob.split_at(NONCE_LEN);
    let cipher = Aes256Gcm::new_from_slice(key)?;

    let mut n = [0u8; NONCE_LEN];
    n.copy_from_slice(nonce_bytes);
    let nonce = Nonce::from(n);

    let plaintext = cipher.decrypt(&nonce, ciphertext)?;
    atomic_write(dst, &plaintext)?;
    Ok(())
}

/// Generate a fresh random 256-bit key.
pub fn random_key() -> [u8; KEY_LEN] {
    let mut key = [0u8; KEY_LEN];
    rand::rng().fill(&mut key);
    key
}
