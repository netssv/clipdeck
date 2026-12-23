use crate::popup_row::build_row;
use crate::popup_state::{
    bind_keyboard_nav, close_popup, copy_and_close, pid_file_path, selected_text, PopupState,
};
use crate::store::{ClipEntry, ClipStore};
use crate::style::MATTE_GRAPHITE_CSS;
use gtk::prelude::*;
use gtk::{
    Align, Box as GtkBox, Button, CssProvider, Entry, Label, ListBox, Orientation, PolicyType,
    ScrolledWindow, SelectionMode, WindowPosition,
};
use std::cell::RefCell;
use std::fs;
use std::rc::Rc;

pub fn run_popup() {
    let _ = fs::write(pid_file_path(), std::process::id().to_string());
    if gtk::init().is_err() {
        eprintln!("clipdeck: no se pudo inicializar GTK3");
        return;
    }

    let provider = CssProvider::new();
    let _ = provider.load_from_data(MATTE_GRAPHITE_CSS.as_bytes());
    if let Some(screen) = gtk::gdk::Screen::default() {
        gtk::StyleContext::add_provider_for_screen(
            &screen,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.set_title("ClipDeck");
    win.set_default_size(390, 480);
    win.set_resizable(false);
    win.set_decorated(false);
    win.set_position(WindowPosition::Center);
    win.set_keep_above(true);
    win.set_skip_taskbar_hint(true);
    win.style_context().add_class("clipdeck-window");
    if let Some(visual) = gtk::prelude::GtkWindowExt::screen(&win).and_then(|s| s.rgba_visual()) {
        win.set_visual(Some(&visual));
    }
    win.set_app_paintable(true);

    let shell = GtkBox::new(Orientation::Vertical, 0);
    shell.style_context().add_class("clipdeck-shell");
    win.add(&shell);

    let header = GtkBox::new(Orientation::Horizontal, 8);
    let title = Label::new(Some("Portapapeles"));
    title.style_context().add_class("clipdeck-title");
    title.set_halign(Align::Start);
    let badge = Label::new(Some("Super+V"));
    badge.style_context().add_class("clipdeck-badge");
    header.pack_start(&title, true, true, 0);
    header.pack_end(&badge, false, false, 0);
    shell.pack_start(&header, false, false, 0);

    let search = Entry::new();
    search.set_placeholder_text(Some("Buscar en el historial…"));
    search.style_context().add_class("clipdeck-search");
    shell.pack_start(&search, false, false, 0);

    let scroll = ScrolledWindow::new(None::<&gtk::Adjustment>, None::<&gtk::Adjustment>);
    scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    scroll.style_context().add_class("clipdeck-scroll");
    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    list.style_context().add_class("clipdeck-list");
    scroll.add(&list);
    shell.pack_start(&scroll, true, true, 0);

    let footer = GtkBox::new(Orientation::Horizontal, 8);
    footer.set_margin_top(8);
    let count_lbl = Label::new(None);
    count_lbl.style_context().add_class("clipdeck-footer-label");
    count_lbl.set_halign(Align::Start);
    let clear_btn = Button::with_label("Limpiar");
    clear_btn.style_context().add_class("clipdeck-clear-btn");
    clear_btn.set_can_focus(false);
    footer.pack_start(&count_lbl, true, true, 0);
    footer.pack_end(&clear_btn, false, false, 0);
    shell.pack_start(&footer, false, false, 0);

    let state = Rc::new(RefCell::new(PopupState {
        store: ClipStore::load(),
        visible_ids: Vec::new(),
    }));
    let rebuild: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));

    let (list_c, search_c, count_c) = (list.clone(), search.clone(), count_lbl.clone());
    let (state_c, rebuild_ref) = (Rc::clone(&state), Rc::clone(&rebuild));
    let rebuild_fn: Rc<dyn Fn()> = Rc::new(move || {
        for child in list_c.children() {
            list_c.remove(&child);
        }
        let query = search_c.text().to_string();
        let snapshot: Vec<ClipEntry> = {
            let mut st = state_c.borrow_mut();
            let cloned: Vec<ClipEntry> = st
                .store
                .ordered_filtered(&query)
                .into_iter()
                .cloned()
                .collect();
            st.visible_ids = cloned.iter().map(|e| e.id).collect();
            cloned
        };
        let total = snapshot.len();
        count_c.set_text(&format!(
            "{} {}",
            total,
            if total == 1 { "elemento" } else { "elementos" }
        ));
        if snapshot.is_empty() {
            let msg = if query.trim().is_empty() {
                "El historial está vacío.\nCopia texto para empezar."
            } else {
                "Sin coincidencias."
            };
            let empty = Label::new(Some(msg));
            empty.set_justify(gtk::Justification::Center);
            empty.style_context().add_class("clipdeck-empty");
            list_c.add(&empty);
            list_c.show_all();
            return;
        }
        for entry in snapshot {
            list_c.add(&build_row(&entry, Rc::clone(&state_c), Rc::clone(&rebuild_ref)));
        }
        list_c.show_all();
        if let Some(first) = list_c.row_at_index(0) {
            list_c.select_row(Some(&first));
        }
    });
    *rebuild.borrow_mut() = Some(Rc::clone(&rebuild_fn));
    rebuild_fn();

    let rf = Rc::clone(&rebuild_fn);
    search.connect_changed(move |_| rf());

    let (st_act, win_act) = (Rc::clone(&state), win.clone());
    list.connect_row_activated(move |_, row| {
        if let Some(t) = selected_text(&st_act, row.index()) {
            copy_and_close(&t, &win_act);
        }
    });

    let (st_clr, rf_clr) = (Rc::clone(&state), Rc::clone(&rebuild_fn));
    clear_btn.connect_clicked(move |_| {
        let changed = {
            let mut st = st_clr.borrow_mut();
            let c = st.store.clear_unpinned();
            if c {
                let _ = st.store.save();
            }
            c
        };
        if changed {
            rf_clr();
        }
    });

    bind_keyboard_nav(&win, &list, &state);

    win.connect_focus_out_event(|w, _| {
        close_popup(w);
        gtk::glib::Propagation::Proceed
    });
    win.connect_delete_event(|_, _| {
        let _ = fs::remove_file(pid_file_path());
        gtk::main_quit();
        gtk::glib::Propagation::Proceed
    });

    win.show_all();
    search.grab_focus();
    gtk::main();
    let _ = fs::remove_file(pid_file_path());
}
