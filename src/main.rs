mod crypto;
mod keyring;
mod paths;
mod session;
mod ui;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    // Workarounds for WebKitGTK on Wayland + NVIDIA.
    // SAFETY: single-threaded init phase, before any other threads spawn.
    #[cfg(target_os = "linux")]
    unsafe {
        std::env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "1");
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    keyring::install_store()?;
    let key = keyring::get_or_create_key()?;

    let persistent_dir = paths::persistent_dir();
    let runtime_dir = paths::runtime_dir();

    println!("Persistent: {}", persistent_dir.display());
    println!("Runtime:    {}", runtime_dir.display());

    let session = session::Session::new(persistent_dir, runtime_dir, key);
    session.restore().unwrap_or_else(|e| {
        eprintln!("Could not restore session ({e}); starting fresh.");
        session.clear().ok();
    });

    ui::run(session)
    //test
}
