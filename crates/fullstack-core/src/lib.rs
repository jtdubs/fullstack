pub mod complex;
pub mod engine;
pub mod error;
pub mod financial;
pub mod format;
pub mod lexer;
pub mod number;
pub mod numerical;
pub mod reference;
pub mod units;

pub use complex::Complex;
pub use engine::{AngleMode, Calculator, CalculatorState, Value};
pub use error::CalcError;
pub use format::{
    FormatOptions, NumberBase, NumberFormat, format_complex_with, format_multibase_summary,
    format_number, format_number_with,
};
pub use number::Number;
pub use reference::{
    ReferenceEntry, ReferenceKind, all_entries, complete_prefix, parse_help_command, search_entries,
};
pub use units::{Dimension, UnitExpr};
