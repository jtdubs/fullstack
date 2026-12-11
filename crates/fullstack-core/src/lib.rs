pub mod engine;
pub mod error;
pub mod lexer;
pub mod units;

pub use engine::{Calculator, Value, format_decimal};
pub use error::CalcError;
pub use units::{Dimension, UnitExpr};
