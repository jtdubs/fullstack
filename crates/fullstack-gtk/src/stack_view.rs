use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use fullstack_core::{Calculator, Value};
use gtk4::gdk::{self, Rectangle};
use gtk4::glib;
use gtk4::pango::{EllipsizeMode, WrapMode};
use gtk4::prelude::*;
use gtk4::{
    Adjustment, Align, Box as GtkBox, Button, GestureClick, Label, Orientation, Popover, Separator,
};

use crate::mode_bar::{ModeAction, ModeBar, format_value_inline};

pub fn schedule_scroll_to_bottom(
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

pub fn refresh_stack(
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

type ExpandToggle = (Rc<Cell<bool>>, Rc<dyn Fn()>);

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

    let mut expand_toggle: Option<ExpandToggle> = None;

    if let Value::Ident(name) = value {
        let ident = Label::new(Some(&format!("'{name}")));
        ident.add_css_class("stack-ident");
        value_box.append(&ident);
    } else if let Value::Block(body) = value {
        let text = format!("{{{body}}}");
        let blk = Label::new(Some(&text));
        blk.add_css_class("stack-block");
        blk.set_ellipsize(EllipsizeMode::End);
        blk.set_tooltip_text(Some(&text));
        value_box.append(&blk);
    } else if let Value::List(items) = value {
        let opts = calc.format_options();
        let (summary_text, is_ellipsized) = Value::format_list_summary(items, opts, 8, 60);
        let lbl = Label::new(Some(&summary_text));
        lbl.add_css_class("stack-list");
        lbl.set_xalign(1.0);
        lbl.set_ellipsize(EllipsizeMode::End);
        if is_ellipsized {
            let expanded_text = format_list_expanded_preview(items, opts, 200);
            let expanded = Rc::new(Cell::new(false));
            let toggle_btn = Button::builder()
                .label("▸")
                .focus_on_click(false)
                .valign(Align::Start)
                .build();
            toggle_btn.add_css_class("flat");
            toggle_btn.add_css_class("stack-list-toggle");

            let toggle_fn: Rc<dyn Fn()> = {
                let expanded = Rc::clone(&expanded);
                let lbl = lbl.clone();
                let btn = toggle_btn.clone();
                let summary = summary_text.clone();
                let full_preview = expanded_text;
                Rc::new(move || {
                    let next = !expanded.get();
                    expanded.set(next);
                    if next {
                        lbl.set_ellipsize(EllipsizeMode::None);
                        lbl.set_wrap(true);
                        lbl.set_wrap_mode(WrapMode::WordChar);
                        lbl.set_text(&full_preview);
                        btn.set_label("▾");
                    } else {
                        lbl.set_wrap(false);
                        lbl.set_ellipsize(EllipsizeMode::End);
                        lbl.set_text(&summary);
                        btn.set_label("▸");
                    }
                })
            };
            {
                let tf = Rc::clone(&toggle_fn);
                toggle_btn.connect_clicked(move |_| tf());
            }
            value_box.append(&toggle_btn);
            value_box.append(&lbl);
            expand_toggle = Some((expanded, toggle_fn));
        } else {
            value_box.append(&lbl);
        }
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

            let pending_action: Rc<RefCell<Option<ModeAction>>> = Rc::new(RefCell::new(None));
            let pending_toggle: Rc<Cell<bool>> = Rc::new(Cell::new(false));

            if let Some((ref expanded_state, _)) = expand_toggle {
                let label = if expanded_state.get() {
                    "Collapse list"
                } else {
                    "Expand list"
                };
                let toggle_item = build_context_item(label);
                let pt = Rc::clone(&pending_toggle);
                let p = pop.clone();
                toggle_item.connect_clicked(move |_| {
                    pt.set(true);
                    p.popdown();
                });
                menu.append(&toggle_item);
            }

            let pick_btn = build_context_item("Pick to top");
            {
                let pending = Rc::clone(&pending_action);
                let p = pop.clone();
                pick_btn.connect_clicked(move |_| {
                    *pending.borrow_mut() = Some(ModeAction::EvalCommand(format!("{level} pick")));
                    p.popdown();
                });
            }
            menu.append(&pick_btn);

            if is_tos {
                let drop_btn = build_context_item("Drop");
                let pending = Rc::clone(&pending_action);
                let p = pop.clone();
                drop_btn.connect_clicked(move |_| {
                    *pending.borrow_mut() = Some(ModeAction::EvalCommand("drop".to_string()));
                    p.popdown();
                });
                menu.append(&drop_btn);
            }

            pop.set_child(Some(&menu));
            {
                let cb = Rc::clone(&cb);
                let pending = Rc::clone(&pending_action);
                let pt = Rc::clone(&pending_toggle);
                let toggle_fn = expand_toggle.as_ref().map(|(_, f)| Rc::clone(f));
                pop.connect_closed(move |p| {
                    let p = p.clone();
                    let action = pending.borrow_mut().take();
                    let do_toggle = pt.replace(false);
                    let tf = toggle_fn.clone();
                    let cb = Rc::clone(&cb);
                    glib::idle_add_local_once(move || {
                        p.unparent();
                        if do_toggle && let Some(f) = tf {
                            f();
                        }
                        if let Some(act) = action {
                            cb(act);
                        }
                    });
                });
            }
            pop.popup();
        });
        row.add_controller(rclick);
    }

    row
}

fn format_list_expanded_preview(
    items: &[Value],
    opts: fullstack_core::FormatOptions,
    max_preview: usize,
) -> String {
    if items.len() <= max_preview {
        let parts: Vec<String> = items.iter().map(|v| v.format_in_list(opts)).collect();
        return format!("[{}]", parts.join(", "));
    }
    let parts: Vec<String> = items[..max_preview]
        .iter()
        .map(|v| v.format_in_list(opts))
        .collect();
    let remaining = items.len() - max_preview;
    format!("[{}, … ({remaining} more)]", parts.join(", "))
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

pub fn copy_to_clipboard(text: &str) {
    if let Some(display) = gdk::Display::default() {
        display.clipboard().set_text(text);
    }
}
