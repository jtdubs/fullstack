mod config;
mod help_overlay;
mod input;
mod kdl;
mod mode_bar;
mod session;
mod stack_view;

use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use config::Config;
use fullstack_core::{CalcError, Calculator, Value, format_multibase_summary, parse_help_command};
use gtk4::gdk::{self, Key, ModifierType};
use gtk4::gio;
use gtk4::glib;
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    Align, Application, ApplicationWindow, Box as GtkBox, CssProvider, Entry, EventControllerKey,
    Label, Orientation, Overlay, PolicyType, PropagationPhase, ScrolledWindow, Settings,
};
use help_overlay::HelpOverlay;
use input::{TabCompletion, apply_tab_completion, instant_op_for_key, sanitize_pasted_text};
use mode_bar::{ModeAction, ModeBar, format_value_inline};
use session::PersistedSession;
use stack_view::{copy_to_clipboard, refresh_stack, schedule_scroll_to_bottom};

const APP_ID: &str = "io.github.jtdubs.fullstack";

type ActionSlot = Rc<RefCell<Option<Box<dyn Fn(ModeAction)>>>>;

struct AppState {
    calc: Calculator,
    history: Vec<String>,
    history_idx: Option<usize>,
    draft: String,
    persist_session: bool,
    max_history: usize,
    last_width: Option<i32>,
    last_height: Option<i32>,
}

impl AppState {
    fn from_config_and_session(cfg: &Config, restored: Option<PersistedSession>) -> Self {
        let (mut calc, history, last_width, last_height) = match restored {
            Some(sess) if cfg.session.persist => (
                Calculator::from_state(sess.calculator),
                sess.history,
                sess.window_width,
                sess.window_height,
            ),
            _ => (
                Calculator::with_defaults(cfg.defaults.format_options(), cfg.defaults.angle),
                Vec::new(),
                None,
                None,
            ),
        };
        for (name, body) in &cfg.macros {
            let _ = calc.set_config_macro(name.clone(), body);
        }
        Self {
            calc,
            history,
            history_idx: None,
            draft: String::new(),
            persist_session: cfg.session.persist,
            max_history: cfg.session.max_history,
            last_width,
            last_height,
        }
    }

    fn record_history(&mut self, line: &str) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.history.last().map(String::as_str) != Some(trimmed) {
            self.history.push(trimmed.to_string());
            if self.history.len() > self.max_history {
                let drop_count = self.history.len() - self.max_history;
                self.history.drain(..drop_count);
            }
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

    fn save_if_enabled(&self, width: Option<i32>, height: Option<i32>) {
        if !self.persist_session {
            return;
        }
        let w = width.filter(|&v| v > 0).or(self.last_width);
        let h = height.filter(|&v| v > 0).or(self.last_height);
        let sess = PersistedSession::new(
            self.calc.export_state(),
            self.history.clone(),
            self.max_history,
            w,
            h,
        );
        session::save_session(&sess);
    }
}

#[derive(Clone)]
struct UiHandles {
    stack_box: GtkBox,
    scrolled: ScrolledWindow,
    watermark: Label,
    error_label: Label,
    base_label: Label,
    mode_bar: ModeBar,
    pinned_to_bottom: Rc<Cell<bool>>,
    adjusting: Rc<Cell<bool>>,
    scroll_pending: Rc<Cell<bool>>,
    on_row_action: Rc<dyn Fn(ModeAction)>,
}

impl UiHandles {
    fn refresh(&self, calc: &Calculator) {
        self.pinned_to_bottom.set(true);
        self.watermark.set_visible(calc.stack().is_empty());
        refresh_stack(calc, &self.stack_box, &self.mode_bar, &self.on_row_action);
        schedule_scroll_to_bottom(
            &self.scrolled.vadjustment(),
            &self.pinned_to_bottom,
            &self.adjusting,
            &self.scroll_pending,
        );
        self.mode_bar.refresh(calc);
        let summary = match calc.top() {
            Some(Value::Scalar(n)) => {
                format_multibase_summary(n, calc.format_options().number_base)
            }
            _ => None,
        };
        if let Some(text) = summary {
            self.base_label.set_text(&text);
            self.base_label.set_visible(true);
        } else {
            self.base_label.set_visible(false);
        }
    }

    fn show_error(&self, msg: &str) {
        self.error_label.set_text(msg);
        self.error_label.set_visible(true);
    }

    fn clear_error(&self) {
        self.error_label.set_visible(false);
    }

    fn show_copied(&self) {
        self.mode_bar.show_copied();
    }
}

fn main() -> glib::ExitCode {
    let (cfg, cfg_warning) = Config::load();
    if let Some(ref warn) = cfg_warning {
        eprintln!("fullstack: {warn}");
    }

    let cfg = Rc::new(cfg);
    let cfg_warning = Rc::new(cfg_warning);

    let app = Application::builder().application_id(APP_ID).build();
    {
        let cfg = Rc::clone(&cfg);
        app.connect_startup(move |_| load_css_and_theme(&cfg));
    }
    {
        let cfg = Rc::clone(&cfg);
        let cfg_warning = Rc::clone(&cfg_warning);
        app.connect_activate(move |app| {
            if let Some(win) = app.active_window() {
                win.present();
                return;
            }
            build_ui(app, &cfg, cfg_warning.as_deref());
        });
    }
    app.run()
}

fn load_css_and_theme(cfg: &Config) {
    if let (Some(prefer_dark), Some(settings)) = (cfg.theme.prefer_dark(), Settings::default()) {
        settings.set_gtk_application_prefer_dark_theme(prefer_dark);
    }

    let Some(display) = gdk::Display::default() else {
        return;
    };

    // 1. Built-in base CSS.
    let base_provider = CssProvider::new();
    base_provider.load_from_data(include_str!("style.css"));
    gtk4::style_context_add_provider_for_display(
        &display,
        &base_provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    // 2. Dynamic theme preset + font CSS from config.kdl.
    let dyn_css = cfg.dynamic_css();
    if !dyn_css.is_empty() {
        let dyn_provider = CssProvider::new();
        dyn_provider.load_from_data(&dyn_css);
        gtk4::style_context_add_provider_for_display(
            &display,
            &dyn_provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
    }

    // 3. Optional user CSS override ($XDG_CONFIG_HOME/fullstack/style.css).
    // Use `load_from_path` (not `load_from_data`) so relative `@import` rules
    // resolve against the user's config directory.
    if let Some(user_css_path) = config::user_css_path()
        && user_css_path.exists()
    {
        let (user_provider, warnings) = load_user_css_provider(&user_css_path);
        for warning in warnings {
            eprintln!("fullstack: {warning}");
        }
        gtk4::style_context_add_provider_for_display(
            &display,
            &user_provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }
}

fn load_user_css_provider(path: &Path) -> (CssProvider, Vec<String>) {
    let provider = CssProvider::new();
    let warnings = Rc::new(RefCell::new(Vec::new()));
    let handler_id = {
        let warnings = Rc::clone(&warnings);
        let fallback_path = path.display().to_string();
        provider.connect_parsing_error(move |_, section, err| {
            let location = section.to_str();
            let loc = if location.is_empty() {
                fallback_path.as_str()
            } else {
                location.as_str()
            };
            warnings
                .borrow_mut()
                .push(format!("CSS error in {loc}: {err}"));
        })
    };
    provider.load_from_path(path);
    provider.disconnect(handler_id);
    let warnings = Rc::try_unwrap(warnings)
        .expect("parsing-error handler disconnected")
        .into_inner();
    (provider, warnings)
}

fn build_ui(app: &Application, cfg: &Config, startup_warning: Option<&str>) {
    let restored = if cfg.session.persist {
        session::load_session()
    } else {
        None
    };

    let init_width = restored
        .as_ref()
        .and_then(|s| s.window_width)
        .unwrap_or(cfg.window.width)
        .max(cfg.window.min_width);
    let init_height = restored
        .as_ref()
        .and_then(|s| s.window_height)
        .unwrap_or(cfg.window.height)
        .max(cfg.window.min_height);

    let state = Rc::new(RefCell::new(AppState::from_config_and_session(
        cfg, restored,
    )));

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

    // Keep TOS anchored to the bottom across stack updates and vertical window resizes
    // while the user hasn't manually scrolled up into older stack history.
    // Defer `set_value` onto the main loop because `changed` fires inside `GtkViewport`'s
    // `size_allocate`, where a synchronous `queue_allocate` from `value-changed` is dropped.
    let pinned_to_bottom = Rc::new(Cell::new(true));
    let adjusting = Rc::new(Cell::new(false));
    let scroll_pending = Rc::new(Cell::new(false));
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
        let pending = Rc::clone(&scroll_pending);
        vadj.connect_changed(move |adj| {
            if pinned.get() {
                let target = (adj.upper() - adj.page_size()).max(0.0);
                if (adj.value() - target).abs() > 0.5 {
                    schedule_scroll_to_bottom(adj, &pinned, &adj_guard, &pending);
                }
            }
        });
    }

    // Empty-stack watermark (hidden as soon as any value is on the stack).
    let watermark = Label::new(Some("F1 for commands & units  ·  Tab to complete"));
    watermark.add_css_class("empty-watermark");
    watermark.set_halign(Align::Center);
    watermark.set_valign(Align::Center);
    watermark.set_can_target(false);

    let stack_overlay = Overlay::new();
    stack_overlay.set_vexpand(true);
    stack_overlay.set_child(Some(&scrolled));
    stack_overlay.add_overlay(&watermark);

    // Inline error banner (hidden when idle).
    let error_label = Label::new(None);
    error_label.add_css_class("error-bar");
    error_label.set_halign(Align::Fill);
    error_label.set_xalign(0.0);
    error_label.set_wrap(true);
    error_label.set_visible(false);

    // Unobtrusive multi-base programmer readout (only visible in HEX/BIN/OCT mode).
    let base_label = Label::new(None);
    base_label.add_css_class("base-bar");
    base_label.set_halign(Align::Fill);
    base_label.set_xalign(1.0);
    base_label.set_ellipsize(EllipsizeMode::End);
    base_label.set_selectable(true);
    base_label.set_can_focus(false);
    base_label.set_visible(false);

    // Single-line command input.
    let entry = Entry::builder().hexpand(true).build();
    entry.add_css_class("command-entry");

    let input_box = GtkBox::new(Orientation::Horizontal, 0);
    input_box.add_css_class("input-box");
    input_box.append(&entry);

    // Overlay container for the searchable quick-reference / command palette.
    let help_overlay = HelpOverlay::new(&entry);

    // Deferred dispatcher so ModeBar and stack-row popovers can trigger actions cleanly.
    // Use a Weak reference inside `on_action` so `action_slot` -> closure -> `ui` -> `on_action`
    // does not form a strong reference cycle.
    let action_slot: ActionSlot = Rc::new(RefCell::new(None));
    let on_action: Rc<dyn Fn(ModeAction)> = {
        let weak_slot = Rc::downgrade(&action_slot);
        Rc::new(move |action| {
            if let Some(slot) = weak_slot.upgrade()
                && let Some(ref handler) = *slot.borrow()
            {
                handler(action);
            }
        })
    };

    let mode_bar = ModeBar::new(Rc::clone(&on_action));

    root.append(mode_bar.widget());
    root.append(&stack_overlay);
    root.append(&error_label);
    root.append(&base_label);
    root.append(&input_box);

    let overlay = Overlay::new();
    overlay.set_child(Some(&root));
    overlay.add_overlay(help_overlay.widget());
    overlay.set_clip_overlay(help_overlay.widget(), true);

    let ui = UiHandles {
        stack_box,
        scrolled,
        watermark,
        error_label,
        base_label,
        mode_bar,
        pinned_to_bottom,
        adjusting,
        scroll_pending,
        on_row_action: Rc::clone(&on_action),
    };

    let window = ApplicationWindow::builder()
        .application(app)
        .title("fullstack")
        .decorated(cfg.window.decorations)
        .default_width(init_width)
        .default_height(init_height)
        .child(&overlay)
        .build();
    window.set_size_request(cfg.window.min_width, cfg.window.min_height);

    // Wire the mode-bar / stack-row action dispatcher.
    {
        let state = Rc::clone(&state);
        let ui = ui.clone();
        let help = help_overlay.clone();
        let win = window.clone();
        let entry_ref = entry.clone();
        *action_slot.borrow_mut() = Some(Box::new(move |action| {
            match action {
                ModeAction::EvalCommand(cmd) => {
                    let res = state.borrow_mut().calc.eval_line(&cmd);
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                }
                ModeAction::Undo => {
                    let res = state.borrow_mut().calc.undo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                }
                ModeAction::Redo => {
                    let res = state.borrow_mut().calc.redo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                }
                ModeAction::Clear => {
                    {
                        let mut st = state.borrow_mut();
                        st.calc.clear();
                        st.save_if_enabled(Some(win.width()), Some(win.height()));
                    }
                    ui.clear_error();
                    ui.refresh(&state.borrow().calc);
                }
                ModeAction::CopyTop => {
                    if let Some(top) = state.borrow().calc.top() {
                        copy_to_clipboard(&top.to_string());
                        ui.show_copied();
                    }
                }
                ModeAction::OpenHelp => {
                    let vars = formatted_vars(&state.borrow().calc);
                    help.toggle(vars);
                    return;
                }
            }
            entry_ref.grab_focus();
        }));
    }

    // Save session (including window geometry) and release action_slot on close.
    {
        let state = Rc::clone(&state);
        let slot = Rc::clone(&action_slot);
        window.connect_close_request(move |win| {
            let w = win.width();
            let h = win.height();
            state.borrow().save_if_enabled(Some(w), Some(h));
            *slot.borrow_mut() = None;
            glib::Propagation::Proceed
        });
    }

    // Window-level shortcut for toggling the quick-reference overlay (F1 / Ctrl+?).
    {
        let win_keys = EventControllerKey::new();
        win_keys.set_propagation_phase(PropagationPhase::Capture);
        let help = help_overlay.clone();
        let state = Rc::clone(&state);
        win_keys.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(ModifierType::CONTROL_MASK);
            let shift = mods.contains(ModifierType::SHIFT_MASK);
            if key == Key::F1
                || (ctrl && key == Key::question)
                || (ctrl && shift && key == Key::slash)
            {
                let vars = formatted_vars(&state.borrow().calc);
                help.toggle(vars);
                return glib::Propagation::Stop;
            }
            if key == Key::Escape && help.is_visible() {
                help.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(win_keys);
    }

    // Track Tab-completion state and reset it on any normal edit.
    let tab_completion: Rc<RefCell<Option<TabCompletion>>> = Rc::new(RefCell::new(None));
    let applying_completion = Rc::new(Cell::new(false));

    // Clear error and reset tab-completion as soon as the user edits the entry.
    {
        let ui = ui.clone();
        let tab_state = Rc::clone(&tab_completion);
        let completing = Rc::clone(&applying_completion);
        entry.connect_changed(move |_| {
            if !completing.get() {
                *tab_state.borrow_mut() = None;
            }
            if ui.error_label.is_visible() {
                ui.clear_error();
            }
        });
    }

    // Evaluate line on Enter (bare Enter duplicates top-of-stack; `help [query]` opens overlay).
    {
        let state = Rc::clone(&state);
        let ui = ui.clone();
        let help = help_overlay.clone();
        let win = window.clone();
        entry.connect_activate(move |entry| {
            let text = entry.text().to_string();

            if let Some(query) = parse_help_command(&text) {
                entry.set_text("");
                ui.clear_error();
                let vars = formatted_vars(&state.borrow().calc);
                help.open(Some(query), vars);
                return;
            }

            let result = {
                let mut st = state.borrow_mut();
                let res = st.calc.eval_line(&text);
                if res.is_ok() {
                    st.record_history(&text);
                    st.save_if_enabled(Some(win.width()), Some(win.height()));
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
        let win = window.clone();
        let tab_state = Rc::clone(&tab_completion);
        let completing = Rc::clone(&applying_completion);

        key_controller.connect_key_pressed(move |_, key, _, mods| {
            let ctrl = mods.contains(ModifierType::CONTROL_MASK);
            let alt = mods.contains(ModifierType::ALT_MASK);
            let shift = mods.contains(ModifierType::SHIFT_MASK);

            if !ctrl && !alt && entry_ref.selection_bounds().is_none() {
                let current = entry_ref.text().to_string();
                let at_end = entry_ref.position() as usize == current.chars().count();
                if at_end && let Some(op) = instant_op_for_key(&current, key) {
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
                            st.save_if_enabled(Some(win.width()), Some(win.height()));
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
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::BackSpace if ctrl && entry_ref.text().is_empty() => {
                    let res = state.borrow_mut().calc.eval_line("drop");
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::Tab | Key::ISO_Left_Tab if !ctrl && !alt => {
                    let current = entry_ref.text().to_string();
                    if current.is_empty() && key == Key::Tab && !shift {
                        let res = state.borrow_mut().calc.eval_line("swap");
                        handle_stack_action(res, &state.borrow(), &win, &ui);
                        return glib::Propagation::Stop;
                    }
                    let at_end = entry_ref.position() as usize == current.chars().count();
                    if at_end && !current.is_empty() {
                        let reverse = shift || key == Key::ISO_Left_Tab;
                        let st = state.borrow();
                        let var_names = st.calc.all_binding_names();
                        apply_tab_completion(
                            &entry_ref,
                            &current,
                            &var_names,
                            reverse,
                            &tab_state,
                            &completing,
                        );
                    }
                    glib::Propagation::Stop
                }
                Key::z | Key::Z if ctrl && shift => {
                    let res = state.borrow_mut().calc.redo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::z | Key::Z if ctrl => {
                    let res = state.borrow_mut().calc.undo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::y | Key::Y if ctrl => {
                    let res = state.borrow_mut().calc.redo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::l | Key::L if ctrl => {
                    {
                        let mut st = state.borrow_mut();
                        st.calc.clear();
                        st.save_if_enabled(Some(win.width()), Some(win.height()));
                    }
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
                        ui.show_copied();
                    }
                    glib::Propagation::Stop
                }
                Key::v | Key::V if ctrl && !alt => {
                    paste_sanitized_into_entry(&entry_ref);
                    glib::Propagation::Stop
                }
                Key::Insert if shift && !ctrl && !alt => {
                    paste_sanitized_into_entry(&entry_ref);
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        entry.add_controller(key_controller);
    }

    // Render any restored session state and configured mode pills.
    ui.refresh(&state.borrow().calc);
    if let Some(warn) = startup_warning {
        ui.show_error(warn);
    }

    window.present();
    entry.grab_focus();
}

fn paste_sanitized_into_entry(entry: &Entry) {
    let Some(display) = gdk::Display::default() else {
        return;
    };
    let entry = entry.clone();
    display
        .clipboard()
        .read_text_async(gio::Cancellable::NONE, move |res| {
            if let Ok(Some(text)) = res {
                let cleaned = sanitize_pasted_text(text.as_str());
                if cleaned.is_empty() {
                    return;
                }
                if let Some((start, end)) = entry.selection_bounds() {
                    entry.delete_text(start, end);
                }
                let mut pos = entry.position();
                entry.insert_text(&cleaned, &mut pos);
                entry.set_position(pos);
            }
        });
}

fn handle_stack_action(
    res: Result<(), CalcError>,
    st: &AppState,
    win: &ApplicationWindow,
    ui: &UiHandles,
) {
    match res {
        Ok(()) => {
            st.save_if_enabled(Some(win.width()), Some(win.height()));
            ui.clear_error();
            ui.refresh(&st.calc);
        }
        Err(err) => {
            ui.show_error(&err.to_string());
        }
    }
}

fn formatted_vars(calc: &Calculator) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = calc
        .vars()
        .iter()
        .map(|(name, val)| (name.clone(), format_value_inline(calc, val)))
        .collect();
    for (name, body) in calc.config_macros() {
        if !calc.vars().contains_key(name) {
            out.push((name.clone(), format!("{{{body}}}")));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use super::*;

    #[test]
    fn history_navigation_preserves_draft_dedups_and_truncates() {
        let mut cfg = Config::default();
        cfg.session.max_history = 3;
        let mut st = AppState::from_config_and_session(&cfg, None);

        assert_eq!(st.history_up("draft"), None);
        assert_eq!(st.history_down(), None);

        st.record_history("  ");
        assert!(st.history.is_empty());

        st.record_history("1 2 +");
        st.record_history("1 2 +"); // consecutive duplicate ignored
        st.record_history("3 *");
        st.record_history("4 -");
        st.record_history("5 /"); // evicts "1 2 +"
        assert_eq!(st.history, vec!["3 *", "4 -", "5 /"]);

        assert_eq!(st.history_up("in-progress").as_deref(), Some("5 /"));
        assert_eq!(st.history_up("5 /").as_deref(), Some("4 -"));
        assert_eq!(st.history_up("4 -").as_deref(), Some("3 *"));
        assert_eq!(st.history_up("3 *").as_deref(), Some("3 *")); // clamps at oldest

        assert_eq!(st.history_down().as_deref(), Some("4 -"));
        assert_eq!(st.history_down().as_deref(), Some("5 /"));
        assert_eq!(st.history_down().as_deref(), Some("in-progress")); // restores draft
        assert_eq!(st.history_down(), None);
    }

    #[test]
    fn user_css_resolves_relative_imports_and_reports_errors() {
        if let Err(err) = gtk4::init() {
            eprintln!("skipping GTK CssProvider test (no display available): {err}");
            return;
        }

        let dir = env::temp_dir().join(format!("fullstack-css-test-{}", process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");

        let palette_path = dir.join("palette.css");
        let style_path = dir.join("style.css");

        fs::write(&palette_path, "@define-color night0 #2e3440;\n").expect("write palette.css");
        fs::write(
            &style_path,
            "@import \"palette.css\";\nwindow { background-color: @night0; }\n",
        )
        .expect("write style.css");

        let (provider, warnings) = load_user_css_provider(&style_path);
        assert!(
            warnings.is_empty(),
            "expected no CSS warnings for valid relative @import, got: {warnings:?}"
        );
        let serialized = provider.to_str();
        assert!(
            serialized.contains("night0"),
            "expected imported @define-color in serialized CSS, got:\n{serialized}"
        );
        assert!(
            serialized.contains("background-color"),
            "expected window rule in serialized CSS, got:\n{serialized}"
        );

        // Missing relative import should be reported clearly.
        let bad_import_path = dir.join("bad-import.css");
        fs::write(&bad_import_path, "@import \"does-not-exist.css\";\n")
            .expect("write bad-import.css");
        let (_, bad_warnings) = load_user_css_provider(&bad_import_path);
        assert!(
            bad_warnings
                .iter()
                .any(|w| w.contains("does-not-exist.css")),
            "expected warning to mention missing file, got: {bad_warnings:?}"
        );

        // Unreadable / non-file path should also report an error cleanly.
        let (_, dir_warnings) = load_user_css_provider(&dir);
        assert!(
            !dir_warnings.is_empty(),
            "expected error warning when loading a directory as CSS"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
