#[cfg(feature = "alloc")]
use super::ConvertError::{self, *};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;

#[cfg(feature = "alloc")]
impl ConvertError<'_> {
    /// Converts this error into an owned value.
    pub fn into_owned(self) -> ConvertError<'static> {
        match self {
            UnexpectedKind { expected, found } => UnexpectedKind { expected, found },
            MissingField(field) => MissingField(field),
            UnexpectedField(field) => UnexpectedField(Cow::Owned(field.into_owned())),
        }
    }
}
