# deepseek-chat

A security-focused desktop wrapper for [DeepSeek Chat](https://chat.deepseek.com/), written in Rust. It uses `tao` and `wry` to render the web interface in a native window, while ensuring that session cookies are **never persisted to disk in plaintext**. Instead, cookies are encrypted with AES-256-GCM and stored securely, decrypted only into a tmpfs-backed runtime directory during use.

## Features

- **Encrypted session storage** – WebKit cookie stores are encrypted at rest using AES-256-GCM. The encryption key is managed by the system keyring (Secret Service on Linux).
- **Runtime-only plaintext** – Decrypted cookies live exclusively in a tmpfs-backed directory (`$XDG_RUNTIME_DIR/deepseek-chat` or `/dev/shm`), so they vanish on reboot.
- **Atomic writes** – All encryption/decryption operations use `.tmp` + `fsync` + `rename` to prevent partial or corrupted files.
- **Automatic key generation** – On first run, a random 256-bit key is generated and stored in the system keyring; subsequent runs retrieve it transparently.
- **Linux-specific workarounds** – Includes environment variable tweaks for WebKitGTK on Wayland with NVIDIA GPUs.

## How It Works

1. **Startup**
   - `keyring::install_store()` registers the Secret Service backend.
   - `keyring::get_or_create_key()` fetches the existing cookie-encryption key from the system keyring, or generates and stores a new one.
   - `paths::persistent_dir()` and `paths::runtime_dir()` resolve the storage locations.

2. **Session restoration**
   - `Session::restore()` decrypts the persistent cookie file (if it exists) into the runtime directory.
   - If no persistent file exists, any stale tmpfs cookie file is removed.

3. **UI runtime**
   - `ui::run(session)` creates a window and a WebView pointed at `https://chat.deepseek.com/`.
   - The WebView’s `WebContext` is configured to write cookies to the runtime directory, so WebKit never touches persistent disk.

4. **Shutdown**
   - When the window is closed, `Session::persist()` encrypts the runtime cookie file back to the persistent directory and then wipes the plaintext copy.

## Getting Started

### Prerequisites

- **Rust** (edition 2024 or later)
- **Linux** (primary target; macOS/Windows may work but are not officially supported)
- **Secret Service daemon** (e.g., `gnome-keyring`, `ksecretd`, or `oo7`) for keyring access

### Build

```bash
git clone https://github.com/GR3YH4TT3R93/deepseek-chat.git
cd deepseek-chat
cargo build --release
```

### Run

```bash
cargo run --release
```

The application will open a window titled “DeepSeek Chat”. On first launch, it will generate a new encryption key and store it in your system keyring. Subsequent launches will reuse that key to decrypt your saved session.

## Security Model

| Aspect | Implementation |
|--------|----------------|
| **Encryption** | AES-256-GCM (AEAD) with a 12-byte nonce and 16-byte tag |
| **Key management** | Random 256-bit key stored in the system keyring (Secret Service) |
| **Plaintext exposure** | Cookies exist in plaintext only in tmpfs (`/run/user/…` or `/dev/shm`) |
| **Disk artifacts** | Persistent file contains `[nonce][ciphertext+tag]`; no plaintext ever written to disk |
| **Crash safety** | Atomic writes via `.tmp` + `fsync` + `rename` prevent partial writes |
| **Session recovery** | On decryption failure, the session is treated as absent and both cookie copies are cleared |

> **Note:** The security guarantees depend on the integrity of the system keyring and the tmpfs mount. If an attacker can access the keyring or read tmpfs while the app is running, they can recover the cookies.

## Dependencies

| Crate | Purpose |
|-------|---------|
| `tao` | Window creation and event loop |
| `wry` | WebView rendering |
| `aes-gcm` | AES-256-GCM encryption/decryption |
| `rand` | Nonce and key generation |
| `hex` | Key encoding/decoding |
| `keyring` + `keyring-core` | System keyring integration |
| `dbus-secret-service-keyring-store` | Secret Service backend for keyring |
| `dirs` | XDG base directory resolution |

## License

[PPL](LICENSE)

## Contributing

Issues and pull requests are welcome. Please ensure any changes maintain the security properties outlined above.

---
