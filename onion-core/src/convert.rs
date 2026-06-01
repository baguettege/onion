mod from;
mod try_from;
mod into_owned;

use crate::OnionKind;

#[cfg(feature = "alloc")]
use core::convert::Infallible;
#[cfg(feature = "alloc")]
use alloc::borrow::Cow;

/// Returned when converting an [`Onion`](crate::Onion) value into a specific type fails.
#[cfg(feature = "alloc")]
#[derive(Debug, thiserror::Error, Clone)]
pub enum ConvertError<'src> {
    #[error("expected {expected}, found {found}")]
    UnexpectedKind {
        expected: OnionKind,
        found: OnionKind,
    },
    #[error("missing field `{0}`")]
    MissingField(&'static str),
    #[error("unexpected field `{0}`")]
    UnexpectedField(Cow<'src, str>),
}

/// Returned when converting an [`Onion`](crate::Onion) value into a specific type fails
/// because it is the wrong kind.
#[cfg(not(feature = "alloc"))]
#[derive(Debug, thiserror::Error, Clone, Copy)]
#[error("expected {expected}, found {found}")]
pub struct ConvertError {
    pub expected: OnionKind,
    pub found: OnionKind,
}

// `Infallible` can never be constructed, so this impl is purely for
// satisfying bounds like `T::Error: Into<ConvertError>` where `T = Onion`.
#[cfg(feature = "alloc")]
impl From<Infallible> for ConvertError<'_> {
    fn from(infallible: Infallible) -> Self {
        match infallible {}
    }
}
