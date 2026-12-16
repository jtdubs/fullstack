use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use fullstack_core::lexer::is_reserved_name;
use fullstack_core::{AngleMode, Calculator, NumberBase, NumberFormat, Value};
use gtk4::glib;
use gtk4::pango::EllipsizeMode;
use gtk4::prelude::*;
use gtk4::{
    Align, ArrowType, Box as GtkBox, Button, Label, MenuButton, Orientation, Popover, Separator,
    Stack, StackTransitionType, Widget,
};

/// User action triggered from the top mode bar or its popovers.
#[derive(Debug, Clone)]
pub enum ModeAction {
    EvalCommand(String),
    Undo,
    Redo,
    Clear,
    CopyTop,
    OpenHelp,
}

#[derive(Clone)]
struct VarRowData {
    name: String,
    formatted: String,
    is_macro: bool,
    is_config: bool,
}

#[derive(Clone)]
pub struct ModeBar {
    container: GtkBox,
    base_btn: MenuButton,
    base_items: Vec<(NumberBase, Button)>,
    format_btn: MenuButton,
    format_items: Vec<(NumberFormat, Button)>,
    fractions_sub_btn: Button,
    sep_btn: Button,
    angle_btn: MenuButton,
    angle_items: Vec<(AngleMode, Button)>,
    vars_popover: Popover,
    vars_list: GtkBox,
    vars_pending: Rc<RefCell<Option<ModeAction>>>,
    vars_rows: Rc<RefCell<Vec<VarRowData>>>,
    vars_dirty: Rc<Cell<bool>>,
    copy_toast: Label,
    toast_gen: Rc<Cell<u64>>,
    undo_btn: Button,
    redo_btn: Button,
    clear_btn: Button,
    copy_top_btn: Button,
}

impl ModeBar {
    pub fn new(on_action: Rc<dyn Fn(ModeAction)>) -> Self {
        let container = GtkBox::new(Orientation::Horizontal, 4);
        container.add_css_class("mode-bar");

        // --- Number Base pill + popover ---
        let (base_popover, base_pending) = make_popover(&on_action);
        let base_box = GtkBox::new(Orientation::Vertical, 2);
        let mut base_items = Vec::new();
        for (base, label, cmd) in [
            (NumberBase::Dec, "Decimal", "dec"),
            (NumberBase::Hex, "Hexadecimal", "hex"),
            (NumberBase::Bin, "Binary", "bin"),
            (NumberBase::Oct, "Octal", "oct"),
        ] {
            let btn = build_menu_item(label, cmd);
            let pending = Rc::clone(&base_pending);
            let pop = base_popover.clone();
            btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.to_string()));
            });
            base_box.append(&btn);
            base_items.push((base, btn));
        }
        base_popover.set_child(Some(&base_box));

        let base_btn = MenuButton::builder()
            .label("DEC")
            .direction(ArrowType::None)
            .popover(&base_popover)
            .has_frame(false)
            .focus_on_click(false)
            .build();
        base_btn.add_css_class("mode-pill");

        // --- Number Format pill + popover (with in-place Fractions drill-down) ---
        let (format_popover, format_pending) = make_popover(&on_action);
        let format_stack = Stack::new();
        format_stack.set_vhomogeneous(false);
        format_stack.set_hhomogeneous(false);
        format_stack.set_transition_duration(120);

        let format_box = GtkBox::new(Orientation::Vertical, 2);
        let mut format_items = Vec::new();
        for (fmt, label, cmd) in [
            (NumberFormat::Normal, "Normal", "norm"),
            (NumberFormat::Fixed(0), "Fixed 0", "0 fix"),
            (NumberFormat::Fixed(2), "Fixed 2", "2 fix"),
            (NumberFormat::Fixed(4), "Fixed 4", "4 fix"),
            (NumberFormat::Scientific, "Scientific", "sci"),
            (NumberFormat::Engineering, "Engineering", "eng"),
        ] {
            let btn = build_menu_item(label, cmd);
            let pending = Rc::clone(&format_pending);
            let pop = format_popover.clone();
            btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.to_string()));
            });
            format_box.append(&btn);
            format_items.push((fmt, btn));
        }

        format_box.append(&Separator::new(Orientation::Horizontal));
        let fractions_sub_btn = build_menu_item("Fractions", "▸");
        {
            let stack = format_stack.clone();
            fractions_sub_btn.connect_clicked(move |_| {
                stack.set_visible_child_full("fractions", StackTransitionType::SlideLeft);
            });
        }
        format_box.append(&fractions_sub_btn);

        format_box.append(&Separator::new(Orientation::Horizontal));
        let sep_btn = build_menu_item("Thousands (,)", "sep");
        {
            let pending = Rc::clone(&format_pending);
            let pop = format_popover.clone();
            sep_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand("sep".to_string()));
            });
        }
        format_box.append(&sep_btn);

        // Fractions drill-down page (reuses the same Popover; no nested xdg_popup).
        let fractions_box = GtkBox::new(Orientation::Vertical, 2);
        let back_btn = build_menu_item("‹ Format", "");
        {
            let stack = format_stack.clone();
            back_btn.connect_clicked(move |_| {
                stack.set_visible_child_full("main", StackTransitionType::SlideRight);
            });
        }
        fractions_box.append(&back_btn);
        fractions_box.append(&Separator::new(Orientation::Horizontal));

        for (fmt, label, cmd) in [
            (NumberFormat::Rational, "Exact Fraction", "rat"),
            (NumberFormat::MixedRational, "Exact Mixed", "mrat"),
        ] {
            let btn = build_menu_item(label, cmd);
            let pending = Rc::clone(&format_pending);
            let pop = format_popover.clone();
            btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.to_string()));
            });
            fractions_box.append(&btn);
            format_items.push((fmt, btn));
        }

        fractions_box.append(&Separator::new(Orientation::Horizontal));
        for (fmt, label, cmd) in [
            (NumberFormat::Fraction(16), "Fraction (/16)", "16 frac"),
            (NumberFormat::Fraction(24), "Fraction (/24)", "24 frac"),
            (NumberFormat::Mixed(16), "Mixed (/16)", "16 mixed"),
            (NumberFormat::Mixed(24), "Mixed (/24)", "24 mixed"),
            (NumberFormat::Mixed(64), "Mixed (/64)", "64 mixed"),
        ] {
            let btn = build_menu_item(label, cmd);
            let pending = Rc::clone(&format_pending);
            let pop = format_popover.clone();
            btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.to_string()));
            });
            fractions_box.append(&btn);
            format_items.push((fmt, btn));
        }

        format_stack.add_named(&format_box, Some("main"));
        format_stack.add_named(&fractions_box, Some("fractions"));
        format_stack.set_visible_child_name("main");
        format_popover.set_child(Some(&format_stack));
        {
            let stack = format_stack.clone();
            format_popover.connect_closed(move |_| {
                stack.set_visible_child_full("main", StackTransitionType::None);
            });
        }

        let format_btn = MenuButton::builder()
            .label("NORM")
            .direction(ArrowType::None)
            .popover(&format_popover)
            .has_frame(false)
            .focus_on_click(false)
            .build();
        format_btn.add_css_class("mode-pill");

        // --- Angle mode pill + popover ---
        let (angle_popover, angle_pending) = make_popover(&on_action);
        let angle_box = GtkBox::new(Orientation::Vertical, 2);
        let mut angle_items = Vec::new();
        for (mode, label, cmd) in [
            (AngleMode::Radians, "Radians", "radmode"),
            (AngleMode::Degrees, "Degrees", "degmode"),
            (AngleMode::Gradians, "Gradians", "gradmode"),
        ] {
            let btn = build_menu_item(label, cmd);
            let pending = Rc::clone(&angle_pending);
            let pop = angle_popover.clone();
            btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.to_string()));
            });
            angle_box.append(&btn);
            angle_items.push((mode, btn));
        }
        angle_popover.set_child(Some(&angle_box));

        let angle_btn = MenuButton::builder()
            .label("RAD")
            .direction(ArrowType::None)
            .popover(&angle_popover)
            .has_frame(false)
            .focus_on_click(false)
            .build();
        angle_btn.add_css_class("mode-pill");

        // --- Variables pill + popover (always visible) ---
        let vars_popover = Popover::new();
        vars_popover.add_css_class("mode-popover");
        let vars_list = GtkBox::new(Orientation::Vertical, 2);
        vars_popover.set_child(Some(&vars_list));
        let vars_pending: Rc<RefCell<Option<ModeAction>>> = Rc::new(RefCell::new(None));
        let vars_rows: Rc<RefCell<Vec<VarRowData>>> = Rc::new(RefCell::new(Vec::new()));
        let vars_dirty = Rc::new(Cell::new(false));
        {
            let pending = Rc::clone(&vars_pending);
            let cb = Rc::clone(&on_action);
            let list = vars_list.clone();
            let pop = vars_popover.clone();
            let rows = Rc::clone(&vars_rows);
            let dirty = Rc::clone(&vars_dirty);
            vars_popover.connect_closed(move |_| {
                if let Some(action) = pending.borrow_mut().take() {
                    dispatch_deferred(&cb, action);
                }
                if dirty.replace(false) {
                    rebuild_vars_list(&list, &pop, &pending, &rows.borrow());
                }
            });
        }

        let vars_btn = MenuButton::builder()
            .label("VARS")
            .direction(ArrowType::None)
            .popover(&vars_popover)
            .has_frame(false)
            .focus_on_click(false)
            .build();
        vars_btn.add_css_class("mode-pill");

        // --- Spacer + transient copy toast ---
        let spacer = GtkBox::new(Orientation::Horizontal, 0);
        spacer.set_hexpand(true);

        let copy_toast = Label::new(Some("Copied"));
        copy_toast.add_css_class("copy-toast");
        copy_toast.set_visible(false);
        let toast_gen = Rc::new(Cell::new(0u64));

        // --- Overflow menu (☰) ---
        let (menu_popover, menu_pending) = make_popover(&on_action);
        let menu_box = GtkBox::new(Orientation::Vertical, 2);

        let undo_btn = build_menu_item("Undo", "Ctrl+Z");
        {
            let pending = Rc::clone(&menu_pending);
            let pop = menu_popover.clone();
            undo_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::Undo);
            });
        }

        let redo_btn = build_menu_item("Redo", "Ctrl+Y");
        {
            let pending = Rc::clone(&menu_pending);
            let pop = menu_popover.clone();
            redo_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::Redo);
            });
        }

        let copy_top_btn = build_menu_item("Copy Top", "Ctrl+C");
        {
            let pending = Rc::clone(&menu_pending);
            let pop = menu_popover.clone();
            copy_top_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::CopyTop);
            });
        }

        let clear_btn = build_menu_item("Clear Stack", "Ctrl+L");
        {
            let pending = Rc::clone(&menu_pending);
            let pop = menu_popover.clone();
            clear_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::Clear);
            });
        }

        let help_menu_btn = build_menu_item("Quick Reference", "F1");
        {
            let pending = Rc::clone(&menu_pending);
            let pop = menu_popover.clone();
            help_menu_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::OpenHelp);
            });
        }

        menu_box.append(&undo_btn);
        menu_box.append(&redo_btn);
        menu_box.append(&Separator::new(Orientation::Horizontal));
        menu_box.append(&copy_top_btn);
        menu_box.append(&clear_btn);
        menu_box.append(&Separator::new(Orientation::Horizontal));
        menu_box.append(&help_menu_btn);
        menu_popover.set_child(Some(&menu_box));

        let menu_btn = MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .direction(ArrowType::None)
            .popover(&menu_popover)
            .has_frame(false)
            .focus_on_click(false)
            .build();
        menu_btn.add_css_class("mode-icon-btn");

        container.append(&base_btn);
        container.append(&format_btn);
        container.append(&angle_btn);
        container.append(&vars_btn);
        container.append(&spacer);
        container.append(&copy_toast);
        container.append(&menu_btn);

        Self {
            container,
            base_btn,
            base_items,
            format_btn,
            format_items,
            fractions_sub_btn,
            sep_btn,
            angle_btn,
            angle_items,
            vars_popover,
            vars_list,
            vars_pending,
            vars_rows,
            vars_dirty,
            copy_toast,
            toast_gen,
            undo_btn,
            redo_btn,
            clear_btn,
            copy_top_btn,
        }
    }

    pub fn widget(&self) -> &GtkBox {
        &self.container
    }

    pub fn refresh(&self, calc: &Calculator) {
        let opts = calc.format_options();

        // Base pill
        let base_label = match opts.number_base {
            NumberBase::Dec => "DEC",
            NumberBase::Hex => "HEX",
            NumberBase::Bin => "BIN",
            NumberBase::Oct => "OCT",
        };
        self.base_btn.set_label(base_label);
        for (base, btn) in &self.base_items {
            set_css_class(btn, "mode-menu-item-active", *base == opts.number_base);
        }

        // Format pill
        let base_fmt = match opts.number_format {
            NumberFormat::Normal => "NORM".to_string(),
            NumberFormat::Fixed(n) => format!("FIX {n}"),
            NumberFormat::Scientific => "SCI".to_string(),
            NumberFormat::Engineering => "ENG".to_string(),
            NumberFormat::Fraction(d) => format!("FRAC {d}"),
            NumberFormat::Mixed(d) => format!("MIXED {d}"),
            NumberFormat::Rational => "RAT".to_string(),
            NumberFormat::MixedRational => "MRAT".to_string(),
        };
        let fmt_label = if opts.thousands_sep {
            format!("{base_fmt} ,")
        } else {
            base_fmt
        };
        self.format_btn.set_label(&fmt_label);
        for (fmt, btn) in &self.format_items {
            set_css_class(btn, "mode-menu-item-active", *fmt == opts.number_format);
        }
        let is_frac_mode = matches!(
            opts.number_format,
            NumberFormat::Fraction(_)
                | NumberFormat::Mixed(_)
                | NumberFormat::Rational
                | NumberFormat::MixedRational
        );
        set_css_class(
            &self.fractions_sub_btn,
            "mode-menu-item-active",
            is_frac_mode,
        );
        set_css_class(&self.sep_btn, "mode-menu-item-active", opts.thousands_sep);

        // Angle pill
        let angle_mode = calc.angle_mode();
        let angle_label = match angle_mode {
            AngleMode::Radians => "RAD",
            AngleMode::Degrees => "DEG",
            AngleMode::Gradians => "GRAD",
        };
        self.angle_btn.set_label(angle_label);
        for (mode, btn) in &self.angle_items {
            set_css_class(btn, "mode-menu-item-active", *mode == angle_mode);
        }

        // Variables & macros popover list: never mutate children while the popover is visible,
        // otherwise GTK4/Wayland can orphan the popover's modal input grab.
        let vars = calc.vars();
        let cfg_macros = calc.config_macros();
        let mut rows = Vec::with_capacity(vars.len() + cfg_macros.len());
        for (name, val) in vars {
            rows.push(VarRowData {
                name: name.clone(),
                formatted: format_value_inline(calc, val),
                is_macro: matches!(val, Value::Block(_)),
                is_config: false,
            });
        }
        for (name, body) in cfg_macros {
            if !vars.contains_key(name) {
                rows.push(VarRowData {
                    name: name.clone(),
                    formatted: format!("[{body}]"),
                    is_macro: true,
                    is_config: true,
                });
            }
        }
        *self.vars_rows.borrow_mut() = rows;
        if self.vars_popover.is_visible() {
            self.vars_dirty.set(true);
        } else {
            self.vars_dirty.set(false);
            rebuild_vars_list(
                &self.vars_list,
                &self.vars_popover,
                &self.vars_pending,
                &self.vars_rows.borrow(),
            );
        }

        // Menu actions sensitivity
        self.undo_btn.set_sensitive(calc.can_undo());
        self.redo_btn.set_sensitive(calc.can_redo());
        let has_stack = !calc.stack().is_empty();
        self.clear_btn.set_sensitive(has_stack);
        self.copy_top_btn.set_sensitive(has_stack);
    }

    pub fn show_copied(&self) {
        let next_gen = self.toast_gen.get().wrapping_add(1);
        self.toast_gen.set(next_gen);
        self.copy_toast.set_visible(true);

        let toast = self.copy_toast.clone();
        let gen_cell = Rc::clone(&self.toast_gen);
        glib::timeout_add_local_once(Duration::from_millis(1200), move || {
            if gen_cell.get() == next_gen {
                toast.set_visible(false);
            }
        });
    }
}

/// Create a popover that only dispatches its queued action after GTK4 finishes
/// closing it and releasing its Wayland modal grab (`closed` signal).
fn make_popover(on_action: &Rc<dyn Fn(ModeAction)>) -> (Popover, Rc<RefCell<Option<ModeAction>>>) {
    let popover = Popover::new();
    popover.add_css_class("mode-popover");
    let pending: Rc<RefCell<Option<ModeAction>>> = Rc::new(RefCell::new(None));
    let pending_ref = Rc::clone(&pending);
    let cb = Rc::clone(on_action);
    popover.connect_closed(move |_| {
        if let Some(action) = pending_ref.borrow_mut().take() {
            dispatch_deferred(&cb, action);
        }
    });
    (popover, pending)
}

fn queue_popover_action(
    popover: &Popover,
    pending: &Rc<RefCell<Option<ModeAction>>>,
    action: ModeAction,
) {
    *pending.borrow_mut() = Some(action);
    popover.popdown();
}

fn rebuild_vars_list(
    vars_list: &GtkBox,
    vars_popover: &Popover,
    vars_pending: &Rc<RefCell<Option<ModeAction>>>,
    rows: &[VarRowData],
) {
    while let Some(child) = vars_list.first_child() {
        vars_list.remove(&child);
    }
    if rows.is_empty() {
        let empty_box = GtkBox::new(Orientation::Vertical, 2);
        empty_box.add_css_class("vars-empty");
        let msg = Label::new(Some("No variables or macros defined"));
        msg.set_halign(Align::Start);
        let hint = Label::new(Some("e.g. 42 'x sto  or  [2 *] 'dbl sto"));
        hint.add_css_class("mode-menu-hint");
        hint.set_halign(Align::Start);
        empty_box.append(&msg);
        empty_box.append(&hint);
        vars_list.append(&empty_box);
        return;
    }

    for item in rows {
        let row = GtkBox::new(Orientation::Horizontal, 4);
        row.add_css_class("var-row");

        // Avoid `tooltip_text` on widgets inside a Popover: on Wayland, nested tooltip
        // xdg_popups inside a grabbing Popover can orphan the input grab on close.
        let recall_btn = Button::builder()
            .focus_on_click(false)
            .hexpand(true)
            .build();
        recall_btn.add_css_class("flat");
        recall_btn.add_css_class("mode-menu-item");

        let inner = GtkBox::new(Orientation::Horizontal, 10);
        let label_text = if item.is_macro {
            item.name.clone()
        } else {
            format!("'{}", item.name)
        };
        let name_lbl = Label::new(Some(&label_text));
        name_lbl.add_css_class("var-name");
        name_lbl.set_halign(Align::Start);

        let val_lbl = Label::new(Some(&item.formatted));
        val_lbl.add_css_class("var-value");
        val_lbl.set_halign(Align::End);
        val_lbl.set_hexpand(true);
        val_lbl.set_ellipsize(EllipsizeMode::End);
        val_lbl.set_max_width_chars(28);

        inner.append(&name_lbl);
        inner.append(&val_lbl);
        recall_btn.set_child(Some(&inner));

        {
            let pending = Rc::clone(vars_pending);
            let pop = vars_popover.clone();
            let cmd = if !item.is_config && is_reserved_name(&item.name) {
                if item.is_macro {
                    format!("'{} load eval", item.name)
                } else {
                    format!("'{} load", item.name)
                }
            } else {
                item.name.clone()
            };
            recall_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.clone()));
            });
        }

        row.append(&recall_btn);

        if item.is_config {
            let cfg_badge = Label::new(Some("cfg"));
            cfg_badge.add_css_class("var-cfg-badge");
            row.append(&cfg_badge);
        } else {
            let del_btn = Button::builder().label("×").focus_on_click(false).build();
            del_btn.add_css_class("flat");
            del_btn.add_css_class("var-delete-btn");
            let pending = Rc::clone(vars_pending);
            let pop = vars_popover.clone();
            let cmd = format!("'{} del", item.name);
            del_btn.connect_clicked(move |_| {
                queue_popover_action(&pop, &pending, ModeAction::EvalCommand(cmd.clone()));
            });
            row.append(&del_btn);
        }

        vars_list.append(&row);
    }
}

/// Defer popover-triggered actions onto the main loop after `Popover::closed`.
fn dispatch_deferred(cb: &Rc<dyn Fn(ModeAction)>, action: ModeAction) {
    let cb = Rc::clone(cb);
    glib::idle_add_local_once(move || {
        cb(action);
    });
}

fn build_menu_item(title: &str, hint: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 16);
    let title_lbl = Label::new(Some(title));
    title_lbl.set_halign(Align::Start);
    title_lbl.set_hexpand(true);

    let hint_lbl = Label::new(Some(hint));
    hint_lbl.add_css_class("mode-menu-hint");
    hint_lbl.set_halign(Align::End);

    row.append(&title_lbl);
    row.append(&hint_lbl);

    let btn = Button::builder().focus_on_click(false).child(&row).build();
    btn.add_css_class("flat");
    btn.add_css_class("mode-menu-item");
    btn
}

fn set_css_class(widget: &impl IsA<Widget>, class: &str, enabled: bool) {
    if enabled {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

pub fn format_value_inline(calc: &Calculator, value: &Value) -> String {
    let (num, unit) = calc.format_value(value);
    match (num.is_empty(), unit) {
        (false, None) => num,
        (false, Some(u)) => format!("{num} {u}"),
        (true, Some(u)) => u,
        (true, None) => value.to_string(),
    }
}
