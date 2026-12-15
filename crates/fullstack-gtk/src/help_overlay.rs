use fullstack_core::{ReferenceEntry, ReferenceKind, search_entries};
use gtk4::gdk::{Key, ModifierType};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Entry, EventControllerKey, GestureClick, Label, Orientation, PolicyType,
    PropagationPhase, ScrolledWindow,
};

#[derive(Clone)]
pub struct HelpOverlay {
    backdrop: GtkBox,
    search_entry: Entry,
    results_box: GtkBox,
    count_label: Label,
    main_entry: Entry,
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

        // Header row: title + match count + Esc hint.
        let header = GtkBox::new(Orientation::Horizontal, 8);
        header.add_css_class("help-header");

        let title = Label::new(Some("Quick Reference"));
        title.add_css_class("help-title");
        title.set_halign(Align::Start);
        title.set_hexpand(true);

        let count_label = Label::new(None);
        count_label.add_css_class("help-hint");

        let hint = Label::new(Some("Esc to close"));
        hint.add_css_class("help-hint");

        header.append(&title);
        header.append(&count_label);
        header.append(&hint);

        let search_entry = Entry::builder()
            .hexpand(true)
            .placeholder_text("Filter commands, constants, units, shortcuts...")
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

        card.append(&header);
        card.append(&search_entry);
        card.append(&scrolled);
        backdrop.append(&card);

        let overlay = Self {
            backdrop,
            search_entry,
            results_box,
            count_label,
            main_entry: main_entry.clone(),
        };

        // Live-filter on search text change.
        {
            let ov = overlay.clone();
            overlay.search_entry.connect_changed(move |e| {
                ov.populate(&e.text());
            });
        }

        // Esc / F1 / Ctrl+? inside the search entry closes the overlay and returns focus.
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
                glib::Propagation::Proceed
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

    pub fn open(&self, initial_query: Option<&str>) {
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

    pub fn toggle(&self) {
        if self.is_visible() {
            self.close();
        } else {
            self.open(None);
        }
    }

    fn populate(&self, query: &str) {
        while let Some(child) = self.results_box.first_child() {
            self.results_box.remove(&child);
        }

        let matches = search_entries(query);
        let count_text = if matches.len() == 1 {
            "1 match".to_string()
        } else {
            format!("{} matches", matches.len())
        };
        self.count_label.set_text(&count_text);

        if matches.is_empty() {
            let empty = Label::new(Some("No matching commands, constants, or units."));
            empty.add_css_class("help-empty");
            empty.set_halign(Align::Center);
            empty.set_margin_top(24);
            self.results_box.append(&empty);
            return;
        }

        for item in matches {
            let row = self.build_row(item);
            self.results_box.append(&row);
        }
    }

    fn build_row(&self, item: &ReferenceEntry) -> GtkBox {
        let row = GtkBox::new(Orientation::Vertical, 2);
        row.add_css_class("help-row");

        let top = GtkBox::new(Orientation::Horizontal, 6);

        let name = Label::new(Some(item.name));
        name.add_css_class("help-item-name");
        name.set_halign(Align::Start);
        top.append(&name);

        if !item.aliases.is_empty() {
            let aliases = Label::new(Some(&format!("({})", item.aliases)));
            aliases.add_css_class("help-item-aliases");
            aliases.set_halign(Align::Start);
            aliases.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            top.append(&aliases);
        }

        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        top.append(&spacer);

        if !item.signature.is_empty() {
            let sig = Label::new(Some(item.signature));
            sig.add_css_class("help-item-sig");
            sig.set_halign(Align::End);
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

        row.append(&top);
        row.append(&desc);

        // Clicking a command/constant/unit inserts it into the command bar and closes the overlay.
        if item.kind != ReferenceKind::Shortcut {
            let token = item.name.to_string();
            let ov = self.clone();
            let click = GestureClick::new();
            click.connect_released(move |_, _, _, _| {
                let mut text = ov.main_entry.text().to_string();
                if !text.is_empty() && !text.ends_with(char::is_whitespace) {
                    text.push(' ');
                }
                text.push_str(&token);
                ov.main_entry.set_text(&text);
                ov.close();
            });
            row.add_controller(click);
        }

        row
    }
}
