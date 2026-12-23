mod clipboard;
mod popup;
mod popup_row;
mod popup_state;
mod store;
mod style;

use store::ClipStore;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "toggle".to_string());
    match arg.as_str() {
        "watch" => {
            if let Err(e) = clipboard::run_watcher() {
                eprintln!("clipdeck watch error: {e}");
                std::process::exit(1);
            }
        }
        "ingest" => {
            if let Err(e) = clipboard::ingest_from_stdin() {
                eprintln!("clipdeck ingest error: {e}");
                std::process::exit(1);
            }
        }
        "popup" => {
            popup::run_popup();
        }
        "toggle" => {
            if !popup_state::toggle_existing_popup() {
                popup::run_popup();
            }
        }
        "list" => {
            let store = ClipStore::load();
            for entry in store.ordered_filtered("") {
                let pin = if entry.pinned { "*" } else { " " };
                println!("[{}] #{} {}", pin, entry.id, entry.preview(90));
            }
        }
        "clear" => {
            let mut store = ClipStore::load();
            if store.clear_unpinned() {
                let _ = store.save();
            }
        }
        _ => {
            eprintln!("Usage: clipdeck [watch|ingest|popup|toggle|list|clear]");
            std::process::exit(2);
        }
    }
}
