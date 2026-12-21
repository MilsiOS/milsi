mod evaluator;
mod executor;

pub use executor::{Interpreter, MAX_CALL_DEPTH};

use crate::diagnostics::Span;
use crate::runtime::values::Value;

pub(super) enum Flow {
    Normal,
    Return(Value),
    Break(Span),
    Continue(Span),
}
