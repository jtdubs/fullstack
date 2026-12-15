use thiserror::Error;

use crate::units::Dimension;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CalcError {
    #[error("stack underflow: `{op}` requires {needed} item(s), stack has {available}")]
    StackUnderflow {
        op: String,
        needed: usize,
        available: usize,
    },

    #[error("unknown token: `{0}`")]
    UnknownToken(String),

    #[error("undefined variable: `{0}`")]
    UndefinedVariable(String),

    #[error("dimension mismatch: cannot {op} {lhs} and {rhs}")]
    DimensionMismatch {
        op: &'static str,
        lhs: Dimension,
        rhs: Dimension,
    },

    #[error("division by zero")]
    DivisionByZero,

    #[error("invalid operation: {0}")]
    InvalidOperation(String),

    #[error("math domain error: {0}")]
    MathDomainError(String),

    #[error("numeric overflow")]
    Overflow,

    #[error("nothing to undo")]
    NothingToUndo,

    #[error("nothing to redo")]
    NothingToRedo,
}
