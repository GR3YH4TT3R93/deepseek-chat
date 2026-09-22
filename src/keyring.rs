use crate::crypto::{KEY_LEN, random_key};

const SERVICE: &str = "deepseek-chat";
const USER: &str = "cookie-encryption-key";

/// keyring 4.x does not auto-register a backend. Without this call,
/// `Entry::new()` fails with `NoDefaultStore` even if a Secret Service
/// daemon (ksecretd, oo7, gnome-keyring) is running.
pub fn install_store() -> Result<(), Box<dyn std::error::Error>> {
    let store = dbus_secret_service_keyring_store::Store::new()?;
    keyring_core::set_default_store(store);
    Ok(())
}

/// Fetch the existing cookie-encryption key, or generate and persist one.
pub fn get_or_create_key() -> Result<[u8; KEY_LEN], Box<dyn std::error::Error>> {
    let entry = keyring::Entry::new(SERVICE, USER)?;

    match entry.get_password() {
        Ok(hex_key) => {
            let bytes = hex::decode(&hex_key)?;
            if bytes.len() != KEY_LEN {
                return Err("Keyring returned a key of unexpected length".into());
            }
            let mut key = [0u8; KEY_LEN];
            key.copy_from_slice(&bytes);
            Ok(key)
        }
        Err(keyring::Error::NoEntry) => {
            let key = random_key();
            entry.set_password(&hex::encode(key))?;
            Ok(key)
        }
        Err(e) => Err(e.into()),
    }
}
