use gtk::gdk;
use gtk::glib::prelude::ObjectExt;
use std::io::{Read, Write};
use std::process::{Command, Stdio};

/// Reads clipboard text piped on stdin and stores it.
pub fn ingest_from_stdin() -> std::io::Result<()> {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;
    let mut store = crate::store::ClipStore::load();
    if store.push_text(&buf) {
        store.save()?;
    }
    Ok(())
}

/// Watches the desktop clipboard via GTK `owner-change` events (event-driven, zero polling).
/// Works on GNOME Wayland via XWayland clipboard synchronization (`GDK_BACKEND=x11`).
pub fn run_watcher() -> std::io::Result<()> {
    if gtk::init().is_err() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "failed to initialize GTK for clipboard watcher",
        ));
    }
    let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
    capture_clipboard(&clipboard);
    let cb_clone = clipboard.clone();
    clipboard.connect_local("owner-change", false, move |_| {
        capture_clipboard(&cb_clone);
        None
    });
    gtk::main();
    Ok(())
}

fn capture_clipboard(cb: &gtk::Clipboard) {
    cb.request_text(|_, text| {
        let Some(text) = text else {
            return;
        };
        let mut store = crate::store::ClipStore::load();
        if store.push_text(text) {
            let _ = store.save();
        }
    });
}

/// Copies the given text back to the Wayland clipboard using `wl-copy`.
pub fn copy_text(text: &str) -> std::io::Result<()> {
    let mut child = Command::new("wl-copy")
        .args(["--type", "text/plain;charset=utf-8"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }
    let _ = child.wait()?;
    Ok(())
}
