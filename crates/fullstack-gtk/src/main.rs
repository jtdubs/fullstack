use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fullstack_core::{Calculator, Value};
use gtk4::gdk::{self, Key, ModifierType};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, CssProvider, Entry, EventControllerKey,
    GestureClick, Label, Orientation, PolicyType, PropagationPhase, ScrolledWindow,
};

const APP_ID: &str = "io.github.jtdubs.fullstack";

struct AppState {
    calc: Calculator,
    history: Vec<String>,
    history_idx: Option<usize>,
    draft: String,
}

impl AppState {
    fn new() -> Self {
        Self {
            calc: Calculator::new(),
            history: Vec::new(),
            history_idx: None,
            draft: String::new(),
        }
    }

    fn record_history(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.history.last().map(String::as_str) != Some(trimmed) {
            self.history.push(trimmed.to_string());
        }
        self.history_idx = None;
        self.draft.clear();
    }

    fn history_up(&mut self, current_text: &str) -> Option<String> {
        if self.history.is_empty() {
            return None;
        }
        let next_idx = match self.history_idx {
            None => {
                self.draft = current_text.to_string();
                self.history.len() - 1
            }
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.history_idx = Some(next_idx);
        Some(self.history[next_idx].clone())
    }

    fn history_down(&mut self) -> Option<String> {
        let idx = self.history_idx?;
        if idx + 1 < self.history.len() {
            let next_idx = idx + 1;
            self.history_idx = Some(next_idx);
            Some(self.history[next_idx].clone())
        } else {
            self.history_idx = None;
            Some(self.draft.clone())
        }
    }
}

#[derive(Clone)]
struct UiHandles {
    stack_box: GtkBox,
    scrolled: ScrolledWindow,
    error_label: Label,
    pills_box: GtkBox,
    pinned_to_bottom: Rc<Cell<bool>>,
}

impl UiHandles {
    fn refresh(&self, calc: &Calculator) {
        self.pinned_to_bottom.set(true);
        refresh_stack(calc, &self.stack_box, &self.scrolled);
        refresh_pills(calc, &self.pills_box);
    }

    fn show_error(&self, msg: &str) {
        self.error_label.set_text(msg);
        self.error_label.set_visible(true);
    }

    fn clear_error(&self) {
        self.error_label.set_visible(false);
    }
}

fn main() -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_startup(|_| load_css());
    app.connect_activate(build_ui);
    app.run()
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(include_str!("style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn build_ui(app: &Application) {
    let state = Rc::new(RefCell::new(AppState::new()));

    let root = GtkBox::new(Orientation::Vertical, 0);

    // Bottom-aligned scrollable stack view.
    let stack_box = GtkBox::new(Orientation::Vertical, 0);
    stack_box.add_css_class("stack-container");
    stack_box.set_valign(Align::End);
    stack_box.set_vexpand(true);

    let scrolled = ScrolledWindow::builder()
        .hscrollbar_policy(PolicyType::Automatic)
        .vscrollbar_policy(PolicyType::Automatic)
        .vexpand(true)
        .child(&stack_box)
        .build();

    // Keep TOS anchored to the bottom across vertical window resizes while the user
    // hasn't manually scrolled up into older stack history.
    let pinned_to_bottom = Rc::new(Cell::new(true));
    let adjusting = Rc::new(Cell::new(false));
    {
        let vadj = scrolled.vadjustment();
        let pinned = Rc::clone(&pinned_to_bottom);
        let adj_guard = Rc::clone(&adjusting);
        vadj.connect_value_changed(move |adj| {
            if adj_guard.get() {
                return;
            }
            let max_val = (adj.upper() - adj.page_size()).max(0.0);
            pinned.set(adj.value() >= max_val - 2.0);
        });

        let pinned = Rc::clone(&pinned_to_bottom);
        let adj_guard = Rc::clone(&adjusting);
        vadj.connect_changed(move |adj| {
            if pinned.get() {
                let target = (adj.upper() - adj.page_size()).max(0.0);
                if (adj.value() - target).abs() > 0.5 {
                    adj_guard.set(true);
                    adj.set_value(target);
                    adj_guard.set(false);
                }
            }
        });
    }

    // Inline error banner (hidden when idle).
    let error_label = Label::new(None);
    error_label.add_css_class("error-bar");
    error_label.set_halign(Align::Fill);
    error_label.set_xalign(0.0);
    error_label.set_wrap(true);
    error_label.set_visible(false);

    // Single-line command input + inline status pills (only visible when non-default).
    let entry = Entry::builder()
        .hexpand(true)
        .placeholder_text("5 3 + 2 *   |   3 mi hr / * km hr / to")
        .build();
    entry.add_css_class("command-entry");

    let pills_box = GtkBox::new(Orientation::Horizontal, 4);
    pills_box.add_css_class("status-pills");
    pills_box.set_valign(Align::Center);
    pills_box.set_visible(false);

    let input_box = GtkBox::new(Orientation::Horizontal, 0);
    input_box.add_css_class("input-box");
    input_box.append(&entry);
    input_box.append(&pills_box);

    root.append(&scrolled);
    root.append(&error_label);
    root.append(&input_box);

    let ui = UiHandles {
        stack_box,
        scrolled,
        error_label,
        pills_box,
        pinned_to_bottom,
    };

    let window = ApplicationWindow::builder()
        .application(app)
        .title("fullstack")
        .default_width(420)
        .default_height(380)
        .child(&root)
        .build();

    // Clear error as soon as the user types.
    {
        let ui = ui.clone();
        entry.connect_changed(move |_| {
            if ui.error_label.is_visible() {
                ui.clear_error();
            }
        });
    }

    // Evaluate line on Enter (bare Enter duplicates top-of-stack).
    {
        let state = Rc::clone(&state);
        let ui = ui.clone();
        entry.connect_activate(move |entry| {
            let text = entry.text().to_string();
            let result = {
                let mut st = state.borrow_mut();
                let res = st.calc.eval_line(&text);
                if res.is_ok() {
                    st.record_history(&text);
                }
                res
            };

            match result {
                Ok(()) => {
                    entry.set_text("");
                    ui.clear_error();
                    ui.refresh(&state.borrow().calc);
                }
                Err(err) => {
                    ui.show_error(&err.to_string());
                }
            }
        });
    }

    // Keyboard shortcuts on the Entry (instant ops, history, undo/redo, copy TOS, clear, drop/swap).
    {
        let key_controller = EventControllerKey::new();
        // Capture phase is required so we intercept before Entry's internal GtkText consumes keys.
        key_controller.set_propagation_phase(PropagationPhase::Capture);
        let state = Rc::clone(&state);
        let ui = ui.clone();
        let entry_ref = entry.clone();

        key_controller.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(ModifierType::CONTROL_MASK);
            let alt = mods.contains(ModifierType::ALT_MASK);
            let shift = mods.contains(ModifierType::SHIFT_MASK);

            if !ctrl && !alt && entry_ref.selection_bounds().is_none() {
                let current = entry_ref.text().to_string();
                let at_end = entry_ref.position() as usize == current.chars().count();
                if at_end {
                    if let Some(op) = instant_op_for_key(&current, key) {
                        let line = if current.is_empty() {
                            op.to_string()
                        } else {
                            format!("{current} {op}")
                        };
                        let result = {
                            let mut st = state.borrow_mut();
                            let res = st.calc.eval_line(&line);
                            if res.is_ok() {
                                st.record_history(&line);
                            }
                            res
                        };
                        match result {
                            Ok(()) => {
                                entry_ref.set_text("");
                                ui.clear_error();
                                ui.refresh(&state.borrow().calc);
                            }
                            Err(err) => {
                                ui.show_error(&err.to_string());
                            }
                        }
                        return glib::Propagation::Stop;
                    }
                }
            }

            match key {
                Key::Up if !ctrl => {
                    let current = entry_ref.text().to_string();
                    if let Some(prev) = state.borrow_mut().history_up(&current) {
                        entry_ref.set_text(&prev);
                        entry_ref.set_position(-1);
                    }
                    glib::Propagation::Stop
                }
                Key::Down if !ctrl => {
                    if let Some(next) = state.borrow_mut().history_down() {
                        entry_ref.set_text(&next);
                        entry_ref.set_position(-1);
                    }
                    glib::Propagation::Stop
                }
                Key::Escape => {
                    if !entry_ref.text().is_empty() || ui.error_label.is_visible() {
                        entry_ref.set_text("");
                        ui.clear_error();
                    }
                    glib::Propagation::Stop
                }
                Key::Delete if !ctrl && !alt && entry_ref.text().is_empty() => {
                    let res = state.borrow_mut().calc.eval_line("drop");
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::BackSpace if ctrl && entry_ref.text().is_empty() => {
                    let res = state.borrow_mut().calc.eval_line("drop");
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::Tab if !ctrl && !alt && entry_ref.text().is_empty() => {
                    let res = state.borrow_mut().calc.eval_line("swap");
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::z | Key::Z if ctrl && shift => {
                    let res = state.borrow_mut().calc.redo();
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::z if ctrl => {
                    let res = state.borrow_mut().calc.undo();
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::y if ctrl => {
                    let res = state.borrow_mut().calc.redo();
                    handle_stack_action(res, &state.borrow().calc, &ui);
                    glib::Propagation::Stop
                }
                Key::l | Key::L if ctrl => {
                    state.borrow_mut().calc.clear();
                    ui.clear_error();
                    ui.refresh(&state.borrow().calc);
                    glib::Propagation::Stop
                }
                Key::c | Key::C if ctrl => {
                    // If text is selected in the input box, let GTK copy that selection.
                    if entry_ref.selection_bounds().is_some() {
                        return glib::Propagation::Proceed;
                    }
                    if let Some(top) = state.borrow().calc.top() {
                        copy_to_clipboard(&top.to_string());
                    }
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        entry.add_controller(key_controller);
    }

    window.present();
    entry.grab_focus();
}

fn handle_stack_action(
    res: Result<(), fullstack_core::CalcError>,
    calc: &Calculator,
    ui: &UiHandles,
) {
    match res {
        Ok(()) => {
            ui.clear_error();
            ui.refresh(calc);
        }
        Err(err) => {
            ui.show_error(&err.to_string());
        }
    }
}

fn refresh_stack(calc: &Calculator, stack_box: &GtkBox, scrolled: &ScrolledWindow) {
    while let Some(child) = stack_box.first_child() {
        stack_box.remove(&child);
    }

    let items = calc.stack();
    let len = items.len();
    for (idx, value) in items.iter().enumerate() {
        let level = len - idx;
        let row = build_stack_row(calc, level, value, level == 1);
        stack_box.append(&row);
    }

    // Keep top-of-stack scrolled into view at the bottom.
    let vadj = scrolled.vadjustment();
    glib::idle_add_local_once(move || {
        vadj.set_value((vadj.upper() - vadj.page_size()).max(0.0));
    });
}

fn refresh_pills(calc: &Calculator, pills_box: &GtkBox) {
    while let Some(child) = pills_box.first_child() {
        pills_box.remove(&child);
    }

    let pills = calc.status_pills();
    pills_box.set_visible(!pills.is_empty());
    for text in pills {
        let pill = Label::new(Some(&text));
        pill.add_css_class("status-pill");
        pills_box.append(&pill);
    }
}

fn build_stack_row(calc: &Calculator, level: usize, value: &Value, is_tos: bool) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.add_css_class("stack-row");
    if is_tos {
        row.add_css_class("tos-row");
    }

    let index_label = Label::new(Some(&format!("{level}:")));
    index_label.add_css_class("stack-index");
    index_label.set_xalign(1.0);
    row.append(&index_label);

    let value_box = GtkBox::new(Orientation::Horizontal, 0);
    value_box.set_hexpand(true);
    value_box.set_halign(Align::End);

    if let Value::Ident(name) = value {
        let ident = Label::new(Some(&format!("'{name}")));
        ident.add_css_class("stack-ident");
        value_box.append(&ident);
    } else {
        let (num_str, unit_str) = calc.format_value(value);
        match (num_str.is_empty(), unit_str) {
            (false, None) => {
                let num = Label::new(Some(&num_str));
                num.add_css_class("stack-number");
                value_box.append(&num);
            }
            (false, Some(u)) => {
                let num = Label::new(Some(&num_str));
                num.add_css_class("stack-number");
                let unit = Label::new(Some(&u));
                unit.add_css_class("stack-unit");
                value_box.append(&num);
                value_box.append(&unit);
            }
            (true, Some(u)) => {
                let unit = Label::new(Some(&u));
                unit.add_css_class("stack-pure-unit");
                value_box.append(&unit);
            }
            (true, None) => {}
        }
    }

    row.append(&value_box);

    // Clicking a stack row copies its raw pasteable value (no thousands separators).
    let copy_text = value.to_string();
    let click = GestureClick::new();
    click.connect_released(move |_, _, _, _| {
        copy_to_clipboard(&copy_text);
    });
    row.add_controller(click);

    row
}

fn copy_to_clipboard(text: &str) {
    if let Some(display) = gdk::Display::default() {
        display.clipboard().set_text(text);
    }
}

/// Returns the operator string to execute immediately for a space-gated instant key press,
/// or `None` if the key should be inserted as normal text.
fn instant_op_for_key(current_text: &str, key: Key) -> Option<&'static str> {
    // Once a space has been typed, treat the line as a multi-word expression until Enter.
    if current_text.chars().any(char::is_whitespace) {
        return None;
    }

    let ends_with_exp = current_text.ends_with('e') || current_text.ends_with('E');
    let is_bare_sign = current_text == "-" || current_text == "+";

    match key {
        Key::plus | Key::KP_Add => {
            if ends_with_exp {
                None
            } else {
                Some("+")
            }
        }
        Key::KP_Subtract => {
            if ends_with_exp {
                None
            } else {
                Some("-")
            }
        }
        Key::minus => {
            if current_text.is_empty() || ends_with_exp || is_bare_sign {
                None
            } else {
                Some("-")
            }
        }
        Key::asterisk | Key::KP_Multiply => Some("*"),
        Key::slash | Key::KP_Divide => Some("/"),
        Key::asciicircum => Some("^"),
        Key::percent => Some("%"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instant_ops_fire_on_empty_or_single_token() {
        assert_eq!(instant_op_for_key("", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("1", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("6in", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("3", Key::minus), Some("-"));
        assert_eq!(instant_op_for_key("", Key::KP_Subtract), Some("-"));
        assert_eq!(instant_op_for_key("", Key::asterisk), Some("*"));
        assert_eq!(instant_op_for_key("2", Key::slash), Some("/"));
        assert_eq!(instant_op_for_key("2", Key::asciicircum), Some("^"));
        assert_eq!(instant_op_for_key("3", Key::percent), Some("%"));
    }

    #[test]
    fn instant_ops_respect_negative_scientific_and_multiword() {
        assert_eq!(instant_op_for_key("", Key::minus), None);
        assert_eq!(instant_op_for_key("-", Key::minus), None);
        assert_eq!(instant_op_for_key("1e", Key::minus), None);
        assert_eq!(instant_op_for_key("1E", Key::plus), None);
        assert_eq!(instant_op_for_key("5 3", Key::plus), None);
        assert_eq!(instant_op_for_key("5 ", Key::asterisk), None);
    }
}
