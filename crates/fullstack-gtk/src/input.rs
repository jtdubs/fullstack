use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fullstack_core::complete_prefix;
use gtk4::Entry;
use gtk4::gdk::Key;
use gtk4::prelude::*;

pub struct TabCompletion {
    token_start: usize,
    candidates: Vec<String>,
    index: usize,
}

pub fn apply_tab_completion(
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
        // Extract trailing non-whitespace / non-bracket token.
        let token_start = current
            .rfind(|c: char| c.is_whitespace() || c == '[')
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

/// Returns `true` when `s` is a partial scientific-notation literal ending in `e` or `E`
/// (e.g. `"1e"`, `"-2.5E"`, `".5e"`), and `false` for identifiers/units like `"e"`, `"mile"`, `"acre"`.
fn ends_with_numeric_exp(s: &str) -> bool {
    let Some(prefix) = s.strip_suffix('e').or_else(|| s.strip_suffix('E')) else {
        return false;
    };
    let rest = prefix
        .strip_prefix('+')
        .or_else(|| prefix.strip_prefix('-'))
        .unwrap_or(prefix);
    if rest.is_empty() {
        return false;
    }
    let mut saw_digit = false;
    let mut saw_dot = false;
    for b in rest.bytes() {
        if b.is_ascii_digit() {
            saw_digit = true;
        } else if b == b'_' {
            continue;
        } else if b == b'.' && !saw_dot {
            saw_dot = true;
        } else {
            return false;
        }
    }
    saw_digit
}

/// Returns the operator string to execute immediately for a space-gated instant key press,
/// or `None` if the key should be inserted as normal text.
pub fn instant_op_for_key(current_text: &str, key: Key) -> Option<&'static str> {
    // Once a space or block opener `[` has been typed, treat the line as a multi-word expression until Enter.
    if current_text.chars().any(char::is_whitespace) || current_text.contains('[') {
        return None;
    }

    let ends_with_exp = ends_with_numeric_exp(current_text);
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
        assert_eq!(instant_op_for_key("-2.5e", Key::minus), None);
        assert_eq!(instant_op_for_key(".5E", Key::plus), None);
        assert_eq!(instant_op_for_key("5 3", Key::plus), None);
        assert_eq!(instant_op_for_key("5 ", Key::asterisk), None);
        assert_eq!(instant_op_for_key("[", Key::plus), None);
        assert_eq!(instant_op_for_key("[2", Key::asterisk), None);
    }

    #[test]
    fn instant_ops_still_fire_on_words_ending_in_e() {
        assert_eq!(instant_op_for_key("e", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("e", Key::minus), Some("-"));
        assert_eq!(instant_op_for_key("mile", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("acre", Key::minus), Some("-"));
        assert_eq!(instant_op_for_key("byte", Key::KP_Add), Some("+"));
    }
}
