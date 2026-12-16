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
        // Extract trailing token (also splitting at block/compound-unit delimiters).
        let token_start = current
            .rfind(|c: char| c.is_whitespace() || matches!(c, '[' | '{' | ',' | '*' | '/' | '('))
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

/// Returns `true` when `s` is a plain numeric literal (decimal, scientific, or radix),
/// so unit-syntax operators (`*`, `/`, `^`) should still fire as instant stack operators.
fn is_plain_number(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    let body = s
        .strip_prefix('+')
        .or_else(|| s.strip_prefix('-'))
        .unwrap_or(s);
    if body.is_empty() {
        return false;
    }
    if let Some(hex) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        return !hex.is_empty() && hex.chars().all(|c| c == '_' || c.is_ascii_hexdigit());
    }
    if let Some(bin) = body.strip_prefix("0b").or_else(|| body.strip_prefix("0B")) {
        return !bin.is_empty() && bin.chars().all(|c| matches!(c, '_' | '0' | '1'));
    }
    if let Some(oct) = body.strip_prefix("0o").or_else(|| body.strip_prefix("0O")) {
        return !oct.is_empty() && oct.chars().all(|c| c == '_' || matches!(c, '0'..='7'));
    }

    let bytes = body.as_bytes();
    let mut i = 0;
    let mut has_digits = false;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
        if bytes[i].is_ascii_digit() {
            has_digits = true;
        }
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
            if bytes[i].is_ascii_digit() {
                has_digits = true;
            }
            i += 1;
        }
    }
    if !has_digits {
        return false;
    }
    if i == bytes.len() {
        return true;
    }
    if bytes[i] == b'e' || bytes[i] == b'E' {
        i += 1;
        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
            i += 1;
        }
        let exp_start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        return i > exp_start && i == bytes.len();
    }
    false
}

/// Clean up clipboard text for RPN entry:
/// - collapses newlines/tabs into single spaces so multi-line number lists push cleanly
/// - strips commas used as thousands separators inside numeric tokens (e.g. `1,234,567.89`)
pub fn sanitize_pasted_text(raw: &str) -> String {
    let mut tokens = Vec::new();
    for word in raw.split_whitespace() {
        tokens.push(strip_thousands_commas(word));
    }
    tokens.join(" ")
}

fn strip_thousands_commas(word: &str) -> String {
    if !word.contains(',') {
        return word.to_string();
    }
    let (sign, rest) = if let Some(r) = word.strip_prefix('-') {
        ("-", r)
    } else if let Some(r) = word.strip_prefix('+') {
        ("+", r)
    } else {
        ("", word)
    };
    let (int_part, tail) = match rest.find(|c: char| !c.is_ascii_digit() && c != ',') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    let groups: Vec<&str> = int_part.split(',').collect();
    let valid_grouping = groups.len() >= 2
        && !groups[0].is_empty()
        && groups[0].len() <= 3
        && groups[0].bytes().all(|b| b.is_ascii_digit())
        && groups[1..]
            .iter()
            .all(|g| g.len() == 3 && g.bytes().all(|b| b.is_ascii_digit()));
    if valid_grouping {
        let mut out = String::with_capacity(word.len());
        out.push_str(sign);
        for g in groups {
            out.push_str(g);
        }
        out.push_str(tail);
        out
    } else {
        word.to_string()
    }
}

/// Returns the operator string to execute immediately for a space-gated instant key press,
/// or `None` if the key should be inserted as normal text.
pub fn instant_op_for_key(current_text: &str, key: Key) -> Option<&'static str> {
    // Once a space, list opener `[`, or block opener `{` has been typed, treat the line as a multi-word expression until Enter.
    if current_text.chars().any(char::is_whitespace)
        || current_text.contains('[')
        || current_text.contains('{')
    {
        return None;
    }

    let ends_with_exp = ends_with_numeric_exp(current_text);
    let ends_with_caret = current_text.ends_with('^');
    let is_bare_sign = current_text == "-" || current_text == "+";
    let in_unit_token = !current_text.is_empty() && !is_plain_number(current_text);

    match key {
        Key::plus | Key::KP_Add => {
            if ends_with_exp || ends_with_caret {
                None
            } else {
                Some("+")
            }
        }
        Key::KP_Subtract => {
            if ends_with_exp || ends_with_caret {
                None
            } else {
                Some("-")
            }
        }
        Key::minus => {
            if current_text.is_empty() || ends_with_exp || ends_with_caret || is_bare_sign {
                None
            } else {
                Some("-")
            }
        }
        Key::asterisk | Key::KP_Multiply => {
            if in_unit_token {
                None
            } else {
                Some("*")
            }
        }
        Key::slash | Key::KP_Divide => {
            if in_unit_token {
                None
            } else {
                Some("/")
            }
        }
        Key::asciicircum => {
            if in_unit_token {
                None
            } else {
                Some("^")
            }
        }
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
        assert_eq!(instant_op_for_key("{", Key::plus), None);
        assert_eq!(instant_op_for_key("{2", Key::asterisk), None);
        // Compound unit tokens allow `*`, `/`, `^`, and `^-` without instant firing.
        assert_eq!(instant_op_for_key("5mi", Key::slash), None);
        assert_eq!(instant_op_for_key("km", Key::slash), None);
        assert_eq!(instant_op_for_key("10kW", Key::asterisk), None);
        assert_eq!(instant_op_for_key("100ft", Key::asciicircum), None);
        assert_eq!(instant_op_for_key("m/s^", Key::minus), None);
        // Plain numbers (including hex/sci) still instant-fire `*`, `/`, `^`.
        assert_eq!(instant_op_for_key("0xff", Key::slash), Some("/"));
        assert_eq!(instant_op_for_key("1e3", Key::asterisk), Some("*"));
    }

    #[test]
    fn instant_ops_still_fire_on_words_ending_in_e() {
        assert_eq!(instant_op_for_key("e", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("e", Key::minus), Some("-"));
        assert_eq!(instant_op_for_key("mile", Key::plus), Some("+"));
        assert_eq!(instant_op_for_key("acre", Key::minus), Some("-"));
        assert_eq!(instant_op_for_key("byte", Key::KP_Add), Some("+"));
    }

    #[test]
    fn sanitize_pasted_text_strips_thousands_and_collapses_lines() {
        assert_eq!(sanitize_pasted_text("1,234,567.89"), "1234567.89");
        assert_eq!(sanitize_pasted_text("-12,345"), "-12345");
        assert_eq!(sanitize_pasted_text("1,000km"), "1000km");
        assert_eq!(sanitize_pasted_text("10\n20\r\n30\t40"), "10 20 30 40");
        assert_eq!(
            sanitize_pasted_text("  1,200\n  3,400.50\n  sum  "),
            "1200 3400.50 sum"
        );
        // Malformed comma grouping is left alone.
        assert_eq!(sanitize_pasted_text("12,34"), "12,34");
    }
}
