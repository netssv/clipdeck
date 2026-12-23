use crate::clipboard::copy_text;
use crate::popup_row::move_selection;
use crate::store::ClipStore;
use gtk::gdk::keys::constants as keys;
use gtk::prelude::*;
use gtk::ListBox;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

pub fn pid_file_path() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("clipdeck-popup.pid")
}

/// Closes an already-running popup if present; returns true if one was toggled off.
pub fn toggle_existing_popup() -> bool {
    let path = pid_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return false;
    };
    let Ok(pid) = raw.trim().parse::<i32>() else {
        let _ = fs::remove_file(&path);
        return false;
    };
    let alive = unsafe { libc::kill(pid, 0) == 0 };
    if alive {
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
        let _ = fs::remove_file(&path);
        return true;
    }
    let _ = fs::remove_file(&path);
    false
}

pub struct PopupState {
    pub store: ClipStore,
    pub visible_ids: Vec<u64>,
}

pub fn selected_text(state: &Rc<RefCell<PopupState>>, idx: i32) -> Option<String> {
    if idx < 0 {
        return None;
    }
    let st = state.borrow();
    st.visible_ids
        .get(idx as usize)
        .and_then(|id| st.store.entries.iter().find(|e| e.id == *id))
        .map(|e| e.text.clone())
}

pub fn copy_and_close(text: &str, win: &gtk::Window) {
    let _ = copy_text(text);
    close_popup(win);
}

pub fn close_popup(win: &gtk::Window) {
    let _ = fs::remove_file(pid_file_path());
    win.hide();
    gtk::main_quit();
}

pub fn bind_keyboard_nav(win: &gtk::Window, list: &ListBox, state: &Rc<RefCell<PopupState>>) {
    let (list_k, st_k, win_k) = (list.clone(), Rc::clone(state), win.clone());
    win.connect_key_press_event(move |_, ev| match ev.keyval() {
        keys::Escape => {
            close_popup(&win_k);
            gtk::glib::Propagation::Stop
        }
        keys::Down => {
            move_selection(&list_k, 1);
            gtk::glib::Propagation::Stop
        }
        keys::Up => {
            move_selection(&list_k, -1);
            gtk::glib::Propagation::Stop
        }
        keys::Return | keys::KP_Enter => {
            let idx = list_k.selected_row().map(|r| r.index()).unwrap_or(0);
            if let Some(t) = selected_text(&st_k, idx) {
                copy_and_close(&t, &win_k);
            }
            gtk::glib::Propagation::Stop
        }
        _ => gtk::glib::Propagation::Proceed,
    });
}
