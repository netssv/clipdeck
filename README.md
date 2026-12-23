# ClipDeck

Dynamic matte clipboard history manager for Wayland (GNOME 51 / Fedora) bound to `Super+V`, written in Rust and GTK3.

## Features
- **Instant Overlay (`Super+V`)**: Fast search and selection popup over Wayland/GNOME.
- **Persistent History & Pins**: Stores up to 100 unpinned entries plus unlimited pinned snippets in `~/.local/share/clipdeck/history.json`.
- **Matte Graphite Aesthetic**: Sobriety-first palette (`#1a1917`, `#23211e`, `#f2eee6`, `#d96b38`) with monospace timestamps and metadata badges.
- **Wayland Clipboard Bridge**: Uses `wl-copy` with GTK clipboard change watching.

## Build & Verify
```bash
cargo build --release
python3 scripts/validate-architecture.py
```
