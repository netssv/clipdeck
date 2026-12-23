pub const MATTE_GRAPHITE_CSS: &str = r#"
window.clipdeck-window {
    background-color: transparent;
}

.clipdeck-shell {
    background-color: #1a1917;
    border: 1px solid rgba(255, 248, 238, 0.12);
    border-radius: 12px;
    padding: 12px;
    color: #f2eee6;
    font-family: "Adwaita Sans", sans-serif;
}

.clipdeck-title {
    font-size: 14px;
    font-weight: 700;
    color: #f2eee6;
    letter-spacing: 0.2px;
}

.clipdeck-badge {
    font-family: "Adwaita Mono", monospace;
    font-size: 11px;
    color: #9b948a;
    background-color: #23211e;
    border: 1px solid rgba(255, 248, 238, 0.08);
    border-radius: 5px;
    padding: 2px 6px;
}

.clipdeck-search {
    background-color: #23211e;
    color: #f2eee6;
    caret-color: #d96b38;
    border: 1px solid rgba(255, 248, 238, 0.10);
    border-radius: 8px;
    padding: 7px 10px;
    font-size: 13px;
    margin-top: 8px;
    margin-bottom: 8px;
    box-shadow: none;
}

.clipdeck-search:focus {
    border-color: #d96b38;
}

scrolledwindow.clipdeck-scroll,
list.clipdeck-list {
    background-color: transparent;
    border: none;
}

row.clipdeck-row {
    background-color: #23211e;
    border: 1px solid rgba(255, 248, 238, 0.07);
    border-radius: 8px;
    margin-bottom: 6px;
    padding: 8px 10px;
    color: #f2eee6;
}

row.clipdeck-row:selected,
row.clipdeck-row:hover {
    background-color: #2b2824;
    border-color: #d96b38;
}

row.clipdeck-row-pinned {
    border-left: 3px solid #d96b38;
}

.clipdeck-item-text {
    font-size: 13px;
    color: #f2eee6;
}

.clipdeck-item-meta {
    font-family: "Adwaita Mono", monospace;
    font-size: 10px;
    color: #9b948a;
}

button.clipdeck-icon-btn {
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    color: #9b948a;
    padding: 2px 6px;
    font-size: 11px;
    min-height: 22px;
    min-width: 22px;
    box-shadow: none;
}

button.clipdeck-icon-btn:hover {
    background-color: #35312c;
    color: #f2eee6;
    border-color: rgba(255, 248, 238, 0.12);
}

button.clipdeck-icon-btn.pinned {
    color: #d96b38;
}

button.clipdeck-clear-btn {
    background-color: #23211e;
    border: 1px solid rgba(255, 248, 238, 0.10);
    border-radius: 6px;
    color: #f2eee6;
    font-size: 11px;
    padding: 3px 9px;
    min-height: 24px;
    box-shadow: none;
}

button.clipdeck-clear-btn:hover {
    border-color: #cf5246;
    color: #cf5246;
}

.clipdeck-footer-label {
    font-family: "Adwaita Mono", monospace;
    font-size: 11px;
    color: #9b948a;
}

.clipdeck-empty {
    color: #9b948a;
    font-size: 12px;
    padding: 28px 12px;
}
"#;
