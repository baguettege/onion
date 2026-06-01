use crate::Span;

use core::num::{ParseIntError, ParseFloatError};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;

/// The kind of error that may occur when parsing an [`Onion`](onion_core::Onion) value.
#[derive(thiserror::Error, Debug, Clone)]
pub enum ErrorKind<'src> {
    /// The input ended unexpectedly.
    #[error("unexpected eof")]
    UnexpectedEof,
    /// An unexpected character was encountered.
    #[error("unexpected char `{0}`")]
    UnexpectedChar(char),

    /// An unexpected token was encountered.
    #[cfg(feature = "alloc")]
    #[error("unexpected token `{0}`")]
    UnexpectedToken(Cow<'src, str>),
    /// An unexpected token was encountered.
    #[cfg(not(feature = "alloc"))]
    #[error("unexpected token `{0}`")]
    UnexpectedToken(&'src str),

    /// An invalid 64-bit integer was encountered.
    #[error(transparent)]
    InvalidInt(#[from] ParseIntError),
    /// An invalid 64-bit float was encountered.
    #[error(transparent)]
    InvalidFloat(#[from] ParseFloatError),
}

/// A parse error with a [`Span`] indicating where in the source it occurred.
#[derive(thiserror::Error, Debug, Clone)]
#[error("{span}: {kind}")]
pub struct Error<'src> {
    pub span: Span,
    pub kind: ErrorKind<'src>,
}

pub type Result<'src, T> = core::result::Result<T, Error<'src>>;

#[cfg(feature = "alloc")]
impl ErrorKind<'_> {
    /// Converts this error kind into an owned value.
    pub fn into_owned(self) -> ErrorKind<'static> {
        use ErrorKind::*;

        match self {
            UnexpectedEof => UnexpectedEof,
            UnexpectedChar(v) => UnexpectedChar(v),

            UnexpectedToken(v) => UnexpectedToken(Cow::Owned(v.into_owned())),

            InvalidInt(v) => InvalidInt(v),
            InvalidFloat(v) => InvalidFloat(v),
        }
    }
}

#[cfg(feature = "alloc")]
impl Error<'_> {
    /// Converts this error into an owned value.
    pub fn into_owned(self) -> Error<'static> {
        Error {
            span: self.span,
            kind: self.kind.into_owned(),
        }
    }
}
