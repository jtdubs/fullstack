mod config;
mod help_overlay;
mod mode_bar;
mod session;

use std::cell::{Cell, RefCell};
use std::fs;
use std::rc::Rc;
use std::time::Duration;

use config::Config;
use fullstack_core::{CalcError, Calculator, Value, complete_prefix};
use gtk4::gdk::{self, Key, ModifierType, Rectangle};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Adjustment, Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Entry,
    EventControllerKey, GestureClick, Label, Orientation, Overlay, PolicyType, Popover,
    PropagationPhase, ScrolledWindow, Separator, Settings,
};
use help_overlay::HelpOverlay;
use mode_bar::{ModeAction, ModeBar, format_value_inline};
use session::PersistedSession;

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
        let (calc, history, last_width, last_height) = match restored {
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

struct TabCompletion {
    token_start: usize,
    candidates: Vec<String>,
    index: usize,
}

#[derive(Clone)]
struct UiHandles {
    stack_box: GtkBox,
    scrolled: ScrolledWindow,
    watermark: Label,
    error_label: Label,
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
        app.connect_activate(move |app| build_ui(app, &cfg, cfg_warning.as_deref()));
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
    if let Some(user_css_path) = config::user_css_path() {
        if user_css_path.exists() {
            match fs::read_to_string(&user_css_path) {
                Ok(css) => {
                    let user_provider = CssProvider::new();
                    user_provider.load_from_data(&css);
                    gtk4::style_context_add_provider_for_display(
                        &display,
                        &user_provider,
                        gtk4::STYLE_PROVIDER_PRIORITY_USER,
                    );
                }
                Err(err) => {
                    eprintln!(
                        "fullstack: failed to read {}: {err}",
                        user_css_path.display()
                    );
                }
            }
        }
    }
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

    // Single-line command input.
    let entry = Entry::builder().hexpand(true).build();
    entry.add_css_class("command-entry");

    let input_box = GtkBox::new(Orientation::Horizontal, 0);
    input_box.add_css_class("input-box");
    input_box.append(&entry);

    // Overlay container for the searchable quick-reference / command palette.
    let help_overlay = HelpOverlay::new(&entry);

    // Deferred dispatcher so ModeBar and stack-row popovers can trigger actions cleanly.
    let action_slot: ActionSlot = Rc::new(RefCell::new(None));
    let on_action: Rc<dyn Fn(ModeAction)> = {
        let slot = Rc::clone(&action_slot);
        Rc::new(move |action| {
            if let Some(ref handler) = *slot.borrow() {
                handler(action);
            }
        })
    };

    let mode_bar = ModeBar::new(Rc::clone(&on_action));

    root.append(mode_bar.widget());
    root.append(&stack_overlay);
    root.append(&error_label);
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

    // Save session (including window geometry) on close.
    {
        let state = Rc::clone(&state);
        window.connect_close_request(move |win| {
            let w = win.width();
            let h = win.height();
            state.borrow().save_if_enabled(Some(w), Some(h));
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
                        let var_names: Vec<&str> =
                            st.calc.vars().keys().map(String::as_str).collect();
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
                Key::z if ctrl => {
                    let res = state.borrow_mut().calc.undo();
                    handle_stack_action(res, &state.borrow(), &win, &ui);
                    glib::Propagation::Stop
                }
                Key::y if ctrl => {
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

fn parse_help_command(input: &str) -> Option<&str> {
    let trimmed = input.trim();
    if trimmed.eq_ignore_ascii_case("help") {
        return Some("");
    }
    if trimmed.len() > 4 && trimmed[..4].eq_ignore_ascii_case("help") {
        let rest = &trimmed[4..];
        if rest.starts_with(char::is_whitespace) {
            return Some(rest.trim());
        }
    }
    None
}

fn schedule_scroll_to_bottom(
    vadj: &Adjustment,
    pinned: &Rc<Cell<bool>>,
    adjusting: &Rc<Cell<bool>>,
    scroll_pending: &Rc<Cell<bool>>,
) {
    if scroll_pending.replace(true) {
        return;
    }
    let vadj = vadj.clone();
    let pinned = Rc::clone(pinned);
    let adjusting = Rc::clone(adjusting);
    let pending = Rc::clone(scroll_pending);
    glib::idle_add_local_once(move || {
        pending.set(false);
        if !pinned.get() {
            return;
        }
        let target = (vadj.upper() - vadj.page_size()).max(0.0);
        if (vadj.value() - target).abs() > 0.5 {
            adjusting.set(true);
            vadj.set_value(target);
            adjusting.set(false);
        }
    });
}

fn formatted_vars(calc: &Calculator) -> Vec<(String, String)> {
    calc.vars()
        .iter()
        .map(|(name, val)| (name.clone(), format_value_inline(calc, val)))
        .collect()
}

fn apply_tab_completion(
    entry: &Entry,
    current: &str,
    vars: &[&str],
    reverse: bool,
    tab_state: &Rc<RefCell<Option<TabCompletion>>>,
    completing: &Rc<Cell<bool>>,
) {
    let mut state = tab_state.borrow_mut();
    let replacement = if let Some(ref mut comp) = *state {
        if comp.candidates.is_empty() {
            return;
        }
        let len = comp.candidates.len();
        comp.index = if reverse {
            (comp.index + len - 1) % len
        } else {
            (comp.index + 1) % len
        };
        Some((comp.token_start, comp.candidates[comp.index].clone()))
    } else {
        // Extract trailing non-whitespace token.
        let token_start = current
            .rfind(char::is_whitespace)
            .map(|i| i + current[i..].chars().next().map_or(1, char::len_utf8))
            .unwrap_or(0);
        let prefix = &current[token_start..];
        let candidates = complete_prefix(prefix, vars);
        if candidates.is_empty() {
            None
        } else {
            let first = candidates[0].clone();
            *state = Some(TabCompletion {
                token_start,
                candidates,
                index: 0,
            });
            Some((token_start, first))
        }
    };
    drop(state);

    if let Some((start, candidate)) = replacement {
        let mut next = String::with_capacity(start + candidate.len());
        next.push_str(&current[..start]);
        next.push_str(&candidate);
        completing.set(true);
        entry.set_text(&next);
        entry.set_position(-1);
        completing.set(false);
    }
}

fn refresh_stack(
    calc: &Calculator,
    stack_box: &GtkBox,
    mode_bar: &ModeBar,
    on_action: &Rc<dyn Fn(ModeAction)>,
) {
    while let Some(child) = stack_box.first_child() {
        stack_box.remove(&child);
    }

    let items = calc.stack();
    let len = items.len();
    for (idx, value) in items.iter().enumerate() {
        let level = len - idx;
        let row = build_stack_row(calc, level, value, level == 1, mode_bar, on_action);
        stack_box.append(&row);
    }
}

fn build_stack_row(
    calc: &Calculator,
    level: usize,
    value: &Value,
    is_tos: bool,
    mode_bar: &ModeBar,
    on_action: &Rc<dyn Fn(ModeAction)>,
) -> GtkBox {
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

    let raw_text = value.to_string();
    let formatted_text = format_value_inline(calc, value);

    // Left-click copies raw pasteable value with brief visual feedback.
    {
        let copy_text = raw_text.clone();
        let row_ref = row.clone();
        let bar = mode_bar.clone();
        let click = GestureClick::new();
        click.set_button(1);
        click.connect_released(move |_, _, _, _| {
            copy_to_clipboard(&copy_text);
            bar.show_copied();
            flash_copied_row(&row_ref);
        });
        row.add_controller(click);
    }

    // Right-click opens a compact context menu for copy / pick / drop.
    {
        let row_ref = row.clone();
        let bar = mode_bar.clone();
        let cb = Rc::clone(on_action);
        let rclick = GestureClick::new();
        rclick.set_button(3);
        rclick.connect_pressed(move |_, _, x, y| {
            let pop = Popover::new();
            pop.add_css_class("mode-popover");
            pop.set_has_arrow(false);
            pop.set_parent(&row_ref);
            pop.set_pointing_to(Some(&Rectangle::new(x as i32, y as i32, 1, 1)));

            let menu = GtkBox::new(Orientation::Vertical, 2);

            let copy_raw_btn = build_context_item("Copy value");
            {
                let text = raw_text.clone();
                let bar = bar.clone();
                let row_f = row_ref.clone();
                let p = pop.clone();
                copy_raw_btn.connect_clicked(move |_| {
                    p.popdown();
                    copy_to_clipboard(&text);
                    bar.show_copied();
                    flash_copied_row(&row_f);
                });
            }
            menu.append(&copy_raw_btn);

            if formatted_text != raw_text {
                let copy_fmt_btn = build_context_item("Copy formatted");
                let text = formatted_text.clone();
                let bar = bar.clone();
                let row_f = row_ref.clone();
                let p = pop.clone();
                copy_fmt_btn.connect_clicked(move |_| {
                    p.popdown();
                    copy_to_clipboard(&text);
                    bar.show_copied();
                    flash_copied_row(&row_f);
                });
                menu.append(&copy_fmt_btn);
            }

            menu.append(&Separator::new(Orientation::Horizontal));

            let pick_btn = build_context_item("Pick to top");
            {
                let cb = Rc::clone(&cb);
                let p = pop.clone();
                pick_btn.connect_clicked(move |_| {
                    p.popdown();
                    let cb = Rc::clone(&cb);
                    glib::idle_add_local_once(move || {
                        cb(ModeAction::EvalCommand(format!("{level} pick")));
                    });
                });
            }
            menu.append(&pick_btn);

            if is_tos {
                let drop_btn = build_context_item("Drop");
                let cb = Rc::clone(&cb);
                let p = pop.clone();
                drop_btn.connect_clicked(move |_| {
                    p.popdown();
                    let cb = Rc::clone(&cb);
                    glib::idle_add_local_once(move || {
                        cb(ModeAction::EvalCommand("drop".to_string()));
                    });
                });
                menu.append(&drop_btn);
            }

            pop.set_child(Some(&menu));
            pop.connect_closed(|p| {
                let p = p.clone();
                glib::idle_add_local_once(move || {
                    p.unparent();
                });
            });
            pop.popup();
        });
        row.add_controller(rclick);
    }

    row
}

fn build_context_item(label: &str) -> Button {
    let lbl = Label::new(Some(label));
    lbl.set_halign(Align::Start);
    let btn = Button::builder().focus_on_click(false).child(&lbl).build();
    btn.add_css_class("flat");
    btn.add_css_class("mode-menu-item");
    btn
}

fn flash_copied_row(row: &GtkBox) {
    row.add_css_class("stack-row-copied");
    let row_ref = row.clone();
    glib::timeout_add_local_once(Duration::from_millis(220), move || {
        row_ref.remove_css_class("stack-row-copied");
    });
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

    #[test]
    fn parses_help_commands() {
        assert_eq!(parse_help_command("help"), Some(""));
        assert_eq!(parse_help_command("  HELP  "), Some(""));
        assert_eq!(parse_help_command("help sin"), Some("sin"));
        assert_eq!(
            parse_help_command("help   temperature celsius"),
            Some("temperature celsius")
        );
        assert_eq!(parse_help_command("helper"), None);
        assert_eq!(parse_help_command("5 3 +"), None);
    }
}
