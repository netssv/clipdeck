use crate::popup_state::PopupState;
use crate::store::ClipEntry;
use gtk::prelude::*;
use gtk::{Align, Box as GtkBox, Button, Label, ListBox, ListBoxRow, Orientation};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_row(
    entry: &ClipEntry,
    state: Rc<RefCell<PopupState>>,
    rebuild: Rc<RefCell<Option<Rc<dyn Fn()>>>>,
) -> ListBoxRow {
    let row = ListBoxRow::new();
    row.style_context().add_class("clipdeck-row");
    if entry.pinned {
        row.style_context().add_class("clipdeck-row-pinned");
    }

    let hbox = GtkBox::new(Orientation::Horizontal, 8);
    let vbox = GtkBox::new(Orientation::Vertical, 2);
    let text_lbl = Label::new(Some(&entry.preview(110)));
    text_lbl.set_halign(Align::Start);
    text_lbl.set_xalign(0.0);
    text_lbl.set_ellipsize(gtk::pango::EllipsizeMode::End);
    text_lbl.set_lines(2);
    text_lbl.set_line_wrap(true);
    text_lbl.set_max_width_chars(38);
    text_lbl.style_context().add_class("clipdeck-item-text");

    let meta = format!(
        "{}{} · {} car.",
        if entry.pinned { "fijado · " } else { "" },
        entry.relative_time(),
        entry.text.chars().count()
    );
    let meta_lbl = Label::new(Some(&meta));
    meta_lbl.set_halign(Align::Start);
    meta_lbl.style_context().add_class("clipdeck-item-meta");

    vbox.pack_start(&text_lbl, false, false, 0);
    vbox.pack_start(&meta_lbl, false, false, 0);
    hbox.pack_start(&vbox, true, true, 0);

    let id = entry.id;
    let pin_btn = Button::with_label(if entry.pinned { "★" } else { "☆" });
    pin_btn.set_tooltip_text(Some(if entry.pinned { "Desfijar" } else { "Fijar" }));
    pin_btn.set_can_focus(false);
    pin_btn.style_context().add_class("clipdeck-icon-btn");
    if entry.pinned {
        pin_btn.style_context().add_class("pinned");
    }
    let st_p = Rc::clone(&state);
    let rf_p = Rc::clone(&rebuild);
    pin_btn.connect_clicked(move |_| {
        {
            let mut st = st_p.borrow_mut();
            if st.store.toggle_pin(id) {
                let _ = st.store.save();
            }
        }
        if let Some(f) = rf_p.borrow().clone() {
            f();
        }
    });

    let del_btn = Button::with_label("×");
    del_btn.set_tooltip_text(Some("Eliminar"));
    del_btn.set_can_focus(false);
    del_btn.style_context().add_class("clipdeck-icon-btn");
    let st_d = Rc::clone(&state);
    let rf_d = Rc::clone(&rebuild);
    del_btn.connect_clicked(move |_| {
        {
            let mut st = st_d.borrow_mut();
            if st.store.remove(id) {
                let _ = st.store.save();
            }
        }
        if let Some(f) = rf_d.borrow().clone() {
            f();
        }
    });

    let actions = GtkBox::new(Orientation::Horizontal, 2);
    actions.set_valign(Align::Center);
    actions.pack_start(&pin_btn, false, false, 0);
    actions.pack_start(&del_btn, false, false, 0);
    hbox.pack_end(&actions, false, false, 0);

    row.add(&hbox);
    row
}

pub fn move_selection(list: &ListBox, delta: i32) {
    let count = list.children().len() as i32;
    if count == 0 {
        return;
    }
    let cur = list.selected_row().map(|r| r.index()).unwrap_or(0);
    let next = (cur + delta).clamp(0, count - 1);
    if let Some(row) = list.row_at_index(next) {
        list.select_row(Some(&row));
    }
}
