#[cfg(feature = "alloc")]
use super::Onion::{self, *};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;

#[cfg(feature = "alloc")]
impl Onion<'_> {
    /// Converts this value into an owned value.
    pub fn into_owned(self) -> Onion<'static> {
        match self {
            Null => Null,
            Int(v) => Int(v),
            Float(v) => Float(v),
            Bool(v) => Bool(v),
            Char(v) => Char(v),

            Str(v) => Str(Cow::Owned(v
                .into_owned())),
            List(v) => List(v
                .into_iter()
                .map(Onion::into_owned)
                .collect()),
            Map(v) => Map(v
                .into_iter()
                .map(|(k, v)| (Cow::Owned(k.into_owned()), v.into_owned()))
                .collect()),
        }
    }
}
