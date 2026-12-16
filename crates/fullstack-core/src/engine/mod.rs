mod lists;
mod ops;

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::complex::Complex;
use crate::error::CalcError;
use crate::format::{
    FormatOptions, NumberBase, format_complex_with, format_number, format_number_with,
};
use crate::lexer::{self, Command, Token};
use crate::number::Number;
use crate::units::UnitExpr;

const MAX_UNDO_HISTORY: usize = 500;

/// Angle interpretation mode for bare scalars in trigonometric operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AngleMode {
    #[default]
    Radians,
    Degrees,
    Gradians,
}

/// One of the seven stack value types in `fullstack`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Value {
    Scalar(Number),
    Complex(Complex),
    Quantity(Number, UnitExpr),
    Unit(UnitExpr),
    Ident(String),
    Block(String),
    List(Vec<Value>),
}

impl Value {
    /// Construct a `Value` from a `Complex`, automatically cleaning floating-point dust
    /// and demoting to `Value::Scalar` when the imaginary part is zero.
    pub fn from_complex(z: Complex) -> Self {
        let z = z.clean_dust();
        if z.is_real() {
            Self::Scalar(z.re)
        } else {
            Self::Complex(z)
        }
    }

    pub fn format_parts(&self) -> (String, Option<String>) {
        self.format_parts_with(FormatOptions::raw())
    }

    pub fn format_parts_with(&self, opts: FormatOptions) -> (String, Option<String>) {
        match self {
            Self::Scalar(n) => (format_number_with(n, opts), None),
            Self::Complex(z) => (format_complex_with(z, opts), None),
            Self::Quantity(n, u) => {
                let dec_opts = FormatOptions {
                    number_base: NumberBase::Dec,
                    ..opts
                };
                (format_number_with(n, dec_opts), Some(u.to_string()))
            }
            Self::Unit(u) => (String::new(), Some(u.to_string())),
            Self::Ident(name) => (format!("'{name}"), None),
            Self::Block(body) => (format!("{{{body}}}"), None),
            Self::List(items) => (format_list_with(items, opts), None),
        }
    }

    /// Format a value compactly as an element inside a list literal (glued quantities,
    /// compact complex numbers) so list display is concise and round-trip friendly.
    pub fn format_in_list(&self, opts: FormatOptions) -> String {
        match self {
            Self::Scalar(n) => format_number_with(n, opts),
            Self::Complex(z) => format_complex_compact(z, opts),
            Self::Quantity(n, u) => {
                let dec_opts = FormatOptions {
                    number_base: NumberBase::Dec,
                    ..opts
                };
                format!("{}{}", format_number_with(n, dec_opts), u)
            }
            Self::Unit(u) => u.to_string(),
            Self::Ident(name) => format!("'{name}"),
            Self::Block(body) => format!("{{{body}}}"),
            Self::List(items) => format_list_with(items, opts),
        }
    }

    /// Format a `List` with head+tail ellipsizing when it exceeds `max_items` or `max_chars`.
    /// Returns `(text, was_ellipsized)`.
    pub fn format_list_summary(
        items: &[Value],
        opts: FormatOptions,
        max_items: usize,
        max_chars: usize,
    ) -> (String, bool) {
        let full = format_list_with(items, opts);
        if items.len() <= max_items && full.len() <= max_chars {
            return (full, false);
        }
        if items.len() <= 4 {
            return (full, false);
        }
        let head: Vec<String> = items[..3].iter().map(|v| v.format_in_list(opts)).collect();
        let tail: Vec<String> = items[items.len() - 2..]
            .iter()
            .map(|v| v.format_in_list(opts))
            .collect();
        (
            format!(
                "[{}, …, {}] ({})",
                head.join(", "),
                tail.join(", "),
                items.len()
            ),
            true,
        )
    }
}

fn format_list_with(items: &[Value], opts: FormatOptions) -> String {
    let parts: Vec<String> = items.iter().map(|v| v.format_in_list(opts)).collect();
    format!("[{}]", parts.join(", "))
}

fn format_complex_compact(z: &Complex, opts: FormatOptions) -> String {
    let dec_opts = FormatOptions {
        number_base: NumberBase::Dec,
        ..opts
    };
    if z.im.is_zero() {
        return format_number_with(&z.re, dec_opts);
    }
    let im_mag_str = format_number_with(&z.im.abs(), dec_opts);
    let im_term = if im_mag_str == "1" {
        "i".to_string()
    } else {
        format!("{im_mag_str}i")
    };
    if z.re.is_zero() {
        if z.im.is_negative() {
            format!("-{im_term}")
        } else {
            im_term
        }
    } else {
        let re_str = format_number_with(&z.re, dec_opts);
        if z.im.is_negative() {
            format!("{re_str}-{im_term}")
        } else {
            format!("{re_str}+{im_term}")
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scalar(n) => write!(f, "{}", format_number(n)),
            Self::Complex(z) => write!(f, "{z}"),
            Self::Quantity(n, u) => write!(f, "{} {}", format_number(n), u),
            Self::Unit(u) => write!(f, "{}", u),
            Self::Ident(name) => write!(f, "'{name}"),
            Self::Block(body) => write!(f, "{{{body}}}"),
            Self::List(items) => write!(f, "{}", format_list_with(items, FormatOptions::raw())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    stack: Vec<Value>,
    vars: BTreeMap<String, Value>,
    last_x: Option<Value>,
    format_options: FormatOptions,
    angle_mode: AngleMode,
}

/// Serializable snapshot of a `Calculator`'s persistent state.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CalculatorState {
    pub stack: Vec<Value>,
    pub vars: BTreeMap<String, Value>,
    #[serde(default)]
    pub last_x: Option<Value>,
    pub format_options: FormatOptions,
    pub angle_mode: AngleMode,
}

/// Deterministic RPN calculator state machine with atomic line evaluation and undo/redo history.
#[derive(Debug, Clone, Default)]
pub struct Calculator {
    stack: Vec<Value>,
    vars: BTreeMap<String, Value>,
    config_macros: BTreeMap<String, String>,
    last_x: Option<Value>,
    undo_stack: VecDeque<Snapshot>,
    redo_stack: VecDeque<Snapshot>,
    format_options: FormatOptions,
    angle_mode: AngleMode,
}

impl Calculator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_defaults(format_options: FormatOptions, angle_mode: AngleMode) -> Self {
        Self {
            format_options,
            angle_mode,
            ..Self::default()
        }
    }

    pub fn from_state(state: CalculatorState) -> Self {
        Self {
            stack: state.stack,
            vars: state.vars,
            config_macros: BTreeMap::new(),
            last_x: state.last_x,
            undo_stack: VecDeque::new(),
            redo_stack: VecDeque::new(),
            format_options: state.format_options,
            angle_mode: state.angle_mode,
        }
    }

    pub fn export_state(&self) -> CalculatorState {
        CalculatorState {
            stack: self.stack.clone(),
            vars: self.vars.clone(),
            last_x: self.last_x.clone(),
            format_options: self.format_options,
            angle_mode: self.angle_mode,
        }
    }

    pub fn stack(&self) -> &[Value] {
        &self.stack
    }

    pub fn top(&self) -> Option<&Value> {
        self.stack.last()
    }

    pub fn vars(&self) -> &BTreeMap<String, Value> {
        &self.vars
    }

    pub fn config_macros(&self) -> &BTreeMap<String, String> {
        &self.config_macros
    }

    /// Register a read-only macro loaded from configuration (fallback beneath session `vars`).
    pub fn set_config_macro(
        &mut self,
        name: impl Into<String>,
        body: &str,
    ) -> Result<(), CalcError> {
        let name = name.into();
        if !lexer::is_valid_ident(&name) {
            return Err(CalcError::InvalidOperation(format!(
                "invalid macro name `{name}`"
            )));
        }
        if lexer::is_reserved_name(&name) {
            return Err(CalcError::InvalidOperation(format!(
                "macro name `{name}` conflicts with a built-in command or unit"
            )));
        }
        let canonical = lexer::validate_block(body)?;
        self.config_macros.insert(name, canonical);
        Ok(())
    }

    /// Sorted, deduplicated names of all session variables/macros and config macros.
    pub fn all_binding_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .vars
            .keys()
            .chain(self.config_macros.keys())
            .map(String::as_str)
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    pub fn last_x(&self) -> Option<&Value> {
        self.last_x.as_ref()
    }

    pub fn format_options(&self) -> FormatOptions {
        self.format_options
    }

    pub fn angle_mode(&self) -> AngleMode {
        self.angle_mode
    }

    pub fn format_value(&self, value: &Value) -> (String, Option<String>) {
        value.format_parts_with(self.format_options)
    }

    pub fn status_pills(&self) -> Vec<String> {
        let mut pills = Vec::new();
        match self.angle_mode {
            AngleMode::Radians => {}
            AngleMode::Degrees => pills.push("DEG".to_string()),
            AngleMode::Gradians => pills.push("GRAD".to_string()),
        }
        pills.extend(self.format_options.status_pills());
        pills
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> Result<(), CalcError> {
        let prev = self.undo_stack.pop_back().ok_or(CalcError::NothingToUndo)?;
        let current = Snapshot {
            stack: std::mem::replace(&mut self.stack, prev.stack),
            vars: std::mem::replace(&mut self.vars, prev.vars),
            last_x: std::mem::replace(&mut self.last_x, prev.last_x),
            format_options: std::mem::replace(&mut self.format_options, prev.format_options),
            angle_mode: std::mem::replace(&mut self.angle_mode, prev.angle_mode),
        };
        self.redo_stack.push_back(current);
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), CalcError> {
        let next = self.redo_stack.pop_back().ok_or(CalcError::NothingToRedo)?;
        let current = Snapshot {
            stack: std::mem::replace(&mut self.stack, next.stack),
            vars: std::mem::replace(&mut self.vars, next.vars),
            last_x: std::mem::replace(&mut self.last_x, next.last_x),
            format_options: std::mem::replace(&mut self.format_options, next.format_options),
            angle_mode: std::mem::replace(&mut self.angle_mode, next.angle_mode),
        };
        self.undo_stack.push_back(current);
        Ok(())
    }

    pub fn clear(&mut self) {
        if self.stack.is_empty() {
            return;
        }
        self.push_undo(self.snapshot());
        self.stack.clear();
        self.redo_stack.clear();
    }

    /// Evaluate a full command line atomically.
    ///
    /// - An empty/whitespace-only line duplicates top-of-stack (no-op if the stack is empty).
    /// - On any error, the stack, variables, and modes are left untouched.
    pub fn eval_line(&mut self, line: &str) -> Result<(), CalcError> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if let Some(top) = self.stack.last().cloned() {
                self.push_undo(self.snapshot());
                self.stack.push(top);
                self.redo_stack.clear();
            }
            return Ok(());
        }

        let tokens = lexer::tokenize(trimmed)?;

        // Handle standalone undo/redo without polluting undo history.
        if tokens.len() == 1 {
            match &tokens[0] {
                Token::Command(Command::Undo) => return self.undo(),
                Token::Command(Command::Redo) => return self.redo(),
                _ => {}
            }
        }

        let mut ctx = EvalCtx {
            stack: self.stack.clone(),
            vars: self.vars.clone(),
            config_macros: &self.config_macros,
            last_x: self.last_x.clone(),
            opts: self.format_options,
            angle_mode: self.angle_mode,
            call_depth: 0,
            steps: 0,
            block_computed: false,
            read_only: false,
        };
        for tok in tokens {
            ops::apply_token(&mut ctx, tok)?;
        }

        let state_changed = ctx.stack != self.stack
            || ctx.vars != self.vars
            || ctx.last_x != self.last_x
            || ctx.opts != self.format_options
            || ctx.angle_mode != self.angle_mode;
        if state_changed {
            let prev = Snapshot {
                stack: std::mem::replace(&mut self.stack, ctx.stack),
                vars: std::mem::replace(&mut self.vars, ctx.vars),
                last_x: std::mem::replace(&mut self.last_x, ctx.last_x),
                format_options: std::mem::replace(&mut self.format_options, ctx.opts),
                angle_mode: std::mem::replace(&mut self.angle_mode, ctx.angle_mode),
            };
            self.push_undo(prev);
            self.redo_stack.clear();
        }
        Ok(())
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            stack: self.stack.clone(),
            vars: self.vars.clone(),
            last_x: self.last_x.clone(),
            format_options: self.format_options,
            angle_mode: self.angle_mode,
        }
    }

    fn push_undo(&mut self, snapshot: Snapshot) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(snapshot);
    }
}

pub(super) struct EvalCtx<'a> {
    pub(super) stack: Vec<Value>,
    pub(super) vars: BTreeMap<String, Value>,
    pub(super) config_macros: &'a BTreeMap<String, String>,
    pub(super) last_x: Option<Value>,
    pub(super) opts: FormatOptions,
    pub(super) angle_mode: AngleMode,
    pub(super) call_depth: usize,
    pub(super) steps: usize,
    pub(super) block_computed: bool,
    pub(super) read_only: bool,
}
