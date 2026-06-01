mod from;
mod try_from;

use crate::OnionKind;

/// Returned when converting an [`Onion`](crate::Onion) value into a specific type fails
/// because the value is the wrong kind.
#[derive(Debug, thiserror::Error)]
#[error("expected {expected}, found {found}")]
pub struct ConvertError {
    pub expected: OnionKind,
    pub found: OnionKind,
}
