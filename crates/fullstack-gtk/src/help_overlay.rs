use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fullstack_core::{ReferenceEntry, ReferenceKind, search_entries};
use gtk4::gdk::{Key, ModifierType};
use gtk4::glib;
use gtk4::pango::{EllipsizeMode, WrapMode};
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Entry, EventControllerKey, GestureClick, Label, Orientation, PolicyType,
    PropagationPhase, ScrolledWindow,
};

struct PaletteRow {
    widget: GtkBox,
    insert_token: Option<String>,
}

#[derive(Clone)]
pub struct HelpOverlay {
    backdrop: GtkBox,
    search_entry: Entry,
    results_box: GtkBox,
    scrolled: ScrolledWindow,
    count_label: Label,
    main_entry: Entry,
    vars: Rc<RefCell<Vec<(String, String)>>>,
    rows: Rc<RefCell<Vec<PaletteRow>>>,
    selected_idx: Rc<Cell<Option<usize>>>,
}

impl HelpOverlay {
    pub fn new(main_entry: &Entry) -> Self {
        let backdrop = GtkBox::new(Orientation::Vertical, 0);
        backdrop.add_css_class("help-backdrop");
        backdrop.set_halign(Align::Fill);
        backdrop.set_valign(Align::Fill);
        backdrop.set_hexpand(true);
        backdrop.set_vexpand(true);
        backdrop.set_visible(false);

        let card = GtkBox::new(Orientation::Vertical, 8);
        card.add_css_class("help-card");
        card.set_hexpand(true);
        card.set_vexpand(true);

        // Header row: title + match count (kept compact so the card fits down to min-width).
        let header = GtkBox::new(Orientation::Horizontal, 8);
        header.add_css_class("help-header");

        let title = Label::new(Some("Quick Reference"));
        title.add_css_class("help-title");
        title.set_halign(Align::Start);
        title.set_hexpand(true);
        title.set_ellipsize(EllipsizeMode::End);

        let count_label = Label::new(None);
        count_label.add_css_class("help-hint");

        header.append(&title);
        header.append(&count_label);

        let search_entry = Entry::builder()
            .hexpand(true)
            .width_chars(1)
            .placeholder_text("Filter commands, units, vars...")
            .build();
        search_entry.add_css_class("help-search");

        let results_box = GtkBox::new(Orientation::Vertical, 2);
        results_box.add_css_class("help-results");

        let scrolled = ScrolledWindow::builder()
            .hscrollbar_policy(PolicyType::Never)
            .vscrollbar_policy(PolicyType::Automatic)
            .vexpand(true)
            .hexpand(true)
            .child(&results_box)
            .build();

        let hint = Label::new(Some("↑↓ select · Enter insert · Esc close"));
        hint.add_css_class("help-hint");
        hint.set_halign(Align::Start);
        hint.set_hexpand(true);
        hint.set_ellipsize(EllipsizeMode::End);

        card.append(&header);
        card.append(&search_entry);
        card.append(&scrolled);
        card.append(&hint);
        backdrop.append(&card);

        let overlay = Self {
            backdrop,
            search_entry,
            results_box,
            scrolled,
            count_label,
            main_entry: main_entry.clone(),
            vars: Rc::new(RefCell::new(Vec::new())),
            rows: Rc::new(RefCell::new(Vec::new())),
            selected_idx: Rc::new(Cell::new(None)),
        };

        // Live-filter on search text change.
        {
            let ov = overlay.clone();
            overlay.search_entry.connect_changed(move |e| {
                ov.populate(&e.text());
            });
        }

        // Keyboard navigation inside the command palette search entry.
        {
            let key_ctrl = EventControllerKey::new();
            key_ctrl.set_propagation_phase(PropagationPhase::Capture);
            let ov = overlay.clone();
            key_ctrl.connect_key_pressed(move |_, key, _, mods| {
                let ctrl = mods.contains(ModifierType::CONTROL_MASK);
                let shift = mods.contains(ModifierType::SHIFT_MASK);
                let is_help_toggle = key == Key::F1
                    || (ctrl && key == Key::question)
                    || (ctrl && shift && key == Key::slash);
                if key == Key::Escape || is_help_toggle {
                    ov.close();
                    return glib::Propagation::Stop;
                }
                match key {
                    Key::Down => {
                        ov.move_selection(1);
                        glib::Propagation::Stop
                    }
                    Key::Up => {
                        ov.move_selection(-1);
                        glib::Propagation::Stop
                    }
                    Key::Return | Key::KP_Enter => {
                        ov.activate_selected();
                        glib::Propagation::Stop
                    }
                    _ => glib::Propagation::Proceed,
                }
            });
            overlay.search_entry.add_controller(key_ctrl);
        }

        overlay.populate("");
        overlay
    }

    pub fn widget(&self) -> &GtkBox {
        &self.backdrop
    }

    pub fn is_visible(&self) -> bool {
        self.backdrop.is_visible()
    }

    pub fn open(&self, initial_query: Option<&str>, vars: Vec<(String, String)>) {
        *self.vars.borrow_mut() = vars;
        let query = initial_query.unwrap_or("");
        self.search_entry.set_text(query);
        self.populate(query);
        self.backdrop.set_visible(true);
        self.search_entry.grab_focus();
        self.search_entry.set_position(-1);
    }

    pub fn close(&self) {
        self.backdrop.set_visible(false);
        self.main_entry.grab_focus();
        self.main_entry.set_position(-1);
    }

    pub fn toggle(&self, vars: Vec<(String, String)>) {
        if self.is_visible() {
            self.close();
        } else {
            self.open(None, vars);
        }
    }

    fn insert_and_close(&self, token: &str) {
        let mut text = self.main_entry.text().to_string();
        if !text.is_empty() && !text.ends_with(char::is_whitespace) {
            text.push(' ');
        }
        text.push_str(token);
        self.main_entry.set_text(&text);
        self.close();
    }

    fn activate_selected(&self) {
        let token = self.selected_idx.get().and_then(|idx| {
            self.rows
                .borrow()
                .get(idx)
                .and_then(|r| r.insert_token.clone())
        });
        if let Some(tok) = token {
            self.insert_and_close(&tok);
        }
    }

    fn move_selection(&self, delta: isize) {
        let len = self.rows.borrow().len();
        if len == 0 {
            return;
        }
        let next = match self.selected_idx.get() {
            Some(cur) => {
                let shifted = cur as isize + delta;
                shifted.clamp(0, (len - 1) as isize) as usize
            }
            None => 0,
        };
        self.set_selected(Some(next));
    }

    fn set_selected(&self, next: Option<usize>) {
        let rows = self.rows.borrow();
        if let Some(prev) = self.selected_idx.get() {
            if let Some(row) = rows.get(prev) {
                row.widget.remove_css_class("help-row-selected");
            }
        }
        self.selected_idx.set(next);
        if let Some(idx) = next {
            if let Some(row) = rows.get(idx) {
                row.widget.add_css_class("help-row-selected");
                if let Some(bounds) = row.widget.compute_bounds(&self.results_box) {
                    let vadj = self.scrolled.vadjustment();
                    let top = f64::from(bounds.y());
                    let bottom = top + f64::from(bounds.height());
                    let view_top = vadj.value();
                    let view_bottom = view_top + vadj.page_size();
                    if top < view_top {
                        vadj.set_value(top);
                    } else if bottom > view_bottom {
                        vadj.set_value((bottom - vadj.page_size()).max(0.0));
                    }
                }
            }
        }
    }

    fn populate(&self, query: &str) {
        while let Some(child) = self.results_box.first_child() {
            self.results_box.remove(&child);
        }
        self.rows.borrow_mut().clear();
        self.selected_idx.set(None);

        let terms: Vec<String> = query
            .split_whitespace()
            .map(str::to_ascii_lowercase)
            .collect();

        // Matching user variables appear first.
        let matching_vars: Vec<(String, String)> = self
            .vars
            .borrow()
            .iter()
            .filter(|(name, val)| {
                if terms.is_empty() {
                    return true;
                }
                let name_lc = name.to_ascii_lowercase();
                let val_lc = val.to_ascii_lowercase();
                terms
                    .iter()
                    .all(|t| name_lc.contains(t) || val_lc.contains(t) || "variable".contains(t))
            })
            .cloned()
            .collect();

        let matches = search_entries(query);
        let total = matching_vars.len() + matches.len();
        let count_text = if total == 1 {
            "1 match".to_string()
        } else {
            format!("{total} matches")
        };
        self.count_label.set_text(&count_text);

        if total == 0 {
            let empty = Label::new(Some(
                "No matching commands, constants, units, or variables.",
            ));
            empty.add_css_class("help-empty");
            empty.set_halign(Align::Fill);
            empty.set_xalign(0.5);
            empty.set_wrap(true);
            empty.set_wrap_mode(WrapMode::WordChar);
            empty.set_margin_top(24);
            self.results_box.append(&empty);
            return;
        }

        for (name, formatted) in matching_vars {
            let widget = self.build_var_row(&name, &formatted);
            self.results_box.append(&widget);
            self.rows.borrow_mut().push(PaletteRow {
                widget,
                insert_token: Some(name),
            });
        }

        for item in matches {
            let widget = self.build_row(item);
            let insert_token =
                (item.kind != ReferenceKind::Shortcut).then(|| item.name.to_string());
            self.results_box.append(&widget);
            self.rows.borrow_mut().push(PaletteRow {
                widget,
                insert_token,
            });
        }

        self.scrolled.vadjustment().set_value(0.0);
        // Highlight first insertable row by default (or row 0 if only shortcuts matched).
        let first_selectable = self
            .rows
            .borrow()
            .iter()
            .position(|r| r.insert_token.is_some())
            .or(Some(0));
        self.set_selected(first_selectable);
    }

    fn build_var_row(&self, var_name: &str, formatted_value: &str) -> GtkBox {
        let row = GtkBox::new(Orientation::Vertical, 2);
        row.add_css_class("help-row");

        let top = GtkBox::new(Orientation::Horizontal, 6);

        let name = Label::new(Some(&format!("'{var_name}")));
        name.add_css_class("help-item-name");
        name.set_halign(Align::Start);
        name.set_ellipsize(EllipsizeMode::End);
        top.append(&name);

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        top.append(&spacer);

        let cat = Label::new(Some("Variable"));
        cat.add_css_class("help-item-cat");
        cat.set_halign(Align::End);
        top.append(&cat);

        let desc = Label::new(Some(&format!(
            "= {formatted_value}   (inserts `{var_name}`)"
        )));
        desc.add_css_class("help-item-desc");
        desc.set_halign(Align::Start);
        desc.set_xalign(0.0);
        desc.set_wrap(true);
        desc.set_wrap_mode(WrapMode::WordChar);

        row.append(&top);
        row.append(&desc);

        let token = var_name.to_string();
        let ov = self.clone();
        let click = GestureClick::new();
        click.connect_released(move |_, _, _, _| {
            ov.insert_and_close(&token);
        });
        row.add_controller(click);

        row
    }

    fn build_row(&self, item: &ReferenceEntry) -> GtkBox {
        let row = GtkBox::new(Orientation::Vertical, 2);
        row.add_css_class("help-row");

        let top = GtkBox::new(Orientation::Horizontal, 6);

        let name = Label::new(Some(item.name));
        name.add_css_class("help-item-name");
        name.set_halign(Align::Start);
        name.set_ellipsize(EllipsizeMode::End);
        top.append(&name);

        if !item.aliases.is_empty() {
            let aliases = Label::new(Some(&format!("({})", item.aliases)));
            aliases.add_css_class("help-item-aliases");
            aliases.set_halign(Align::Start);
            aliases.set_ellipsize(EllipsizeMode::End);
            top.append(&aliases);
        }

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        top.append(&spacer);

        if !item.signature.is_empty() {
            let sig = Label::new(Some(item.signature));
            sig.add_css_class("help-item-sig");
            sig.set_halign(Align::End);
            sig.set_ellipsize(EllipsizeMode::End);
            top.append(&sig);
        }

        let cat = Label::new(Some(item.category));
        cat.add_css_class("help-item-cat");
        cat.set_halign(Align::End);
        top.append(&cat);

        let desc = Label::new(Some(item.description));
        desc.add_css_class("help-item-desc");
        desc.set_halign(Align::Start);
        desc.set_xalign(0.0);
        desc.set_wrap(true);
        desc.set_wrap_mode(WrapMode::WordChar);

        row.append(&top);
        row.append(&desc);

        // Clicking a command/constant/unit inserts it into the command bar and closes the overlay.
        if item.kind != ReferenceKind::Shortcut {
            let token = item.name.to_string();
            let ov = self.clone();
            let click = GestureClick::new();
            click.connect_released(move |_, _, _, _| {
                ov.insert_and_close(&token);
            });
            row.add_controller(click);
        }

        row
    }
}
