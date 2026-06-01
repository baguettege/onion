mod from;
mod try_from;

use crate::OnionKind;
use core::convert::Infallible;

/// Returned when converting an [`Onion`](crate::Onion) value into a specific type fails
/// because the value is the wrong kind.
#[derive(Debug, thiserror::Error)]
#[error("expected {expected}, found {found}")]
pub struct ConvertError {
    pub expected: OnionKind,
    pub found: OnionKind,
}

// `Infallible` can never be constructed, so this impl is purely for
// satisfying bounds like `T::Error: Into<ConvertError>` where `T = Onion`.
impl From<Infallible> for ConvertError {
    fn from(infallible: Infallible) -> Self {
        match infallible {}
    }
}
