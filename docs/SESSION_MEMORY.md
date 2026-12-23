# ClipDeck Session Memory

- Goal: Windows `Win+V`-style dynamic clipboard history for Fedora 45 Wayland / GNOME 51.2.
- Stack: Rust + GTK3 (`gtk 0.18`) + `wl-copy` (watcher uses GTK `owner-change` via `GDK_BACKEND=x11` because Mutter 51 lacks `zwlr_data_control_manager_v1`).
- Theme: Matte Graphite (`#1a1917`, `#23211e`, `#f2eee6`, `#d96b38`).
- Keybinding: `<Super>v` freed from `toggle-message-tray` (kept on `<Super>m`) and bound to `custom1` -> `clipdeck toggle`.
- History storage: `~/.local/share/clipdeck/history.json` (max 100 unpinned, unlimited pinned).
