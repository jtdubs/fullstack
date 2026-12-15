pub mod engine;
pub mod error;
pub mod format;
pub mod lexer;
pub mod reference;
pub mod units;

pub use engine::{AngleMode, Calculator, CalculatorState, Value};
pub use error::CalcError;
pub use format::{FormatOptions, NumberBase, NumberFormat, format_decimal, format_decimal_with};
pub use reference::{
    ReferenceEntry, ReferenceKind, all_entries, complete_prefix, parse_help_command, search_entries,
};
pub use units::{Dimension, UnitExpr};
