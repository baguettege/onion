use crate::Onion::{self, *};
use crate::{OnionKind, ConvertError};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

macro_rules! impl_try_from {
    ($(#[$meta:meta])? $T:ty, $kind:expr, $pat:pat => $expr:expr) => {
        $(#[$meta])?
        #[cfg(feature = "alloc")]
        impl<'src> TryFrom<Onion<'src>> for $T {
            type Error = ConvertError<'src>;
            fn try_from(onion: Onion<'src>) -> Result<Self, Self::Error> {
                if let $pat = onion {
                    Ok($expr)
                } else {
                    Err(ConvertError::UnexpectedKind {
                        expected: $kind,
                        found: onion.kind(),
                    })
                }
            }
        }

        $(#[$meta])?
        #[cfg(not(feature = "alloc"))]
        impl<'src> TryFrom<Onion<'src>> for $T {
            type Error = ConvertError;

            fn try_from(onion: Onion<'src>) -> Result<Self, Self::Error> {
                if let $pat = onion {
                    Ok($expr)
                } else {
                    Err(ConvertError {
                        expected: $kind,
                        found: onion.kind(),
                    })
                }
            }
        }
    };
}

impl_try_from!((), OnionKind::Null, Null => ());
impl_try_from!(i64, OnionKind::Int, Int(v) => v);
impl_try_from!(f64, OnionKind::Float, Float(v) => v);
impl_try_from!(bool, OnionKind::Bool, Bool(v) => v);
impl_try_from!(char, OnionKind::Char, Char(v) => v);

impl_try_from!(#[cfg(feature = "alloc")] Cow<'src, str>, OnionKind::Str, Str(v) => v);
impl_try_from!(#[cfg(feature = "alloc")] String, OnionKind::Str, Str(v) => v.into_owned());
impl_try_from!(#[cfg(not(feature = "alloc"))] &'src str, OnionKind::Str, Str(v) => v);

#[cfg(feature = "alloc")]
impl<'src, T> TryFrom<Onion<'src>> for Vec<T>
where
    T: TryFrom<Onion<'src>>,
    T::Error: Into<ConvertError<'src>>,
{
    type Error = ConvertError<'src>;

    fn try_from(onion: Onion<'src>) -> Result<Self, Self::Error> {
        if let List(vec) = onion {
            vec
                .into_iter()
                .map(T::try_from)
                .collect::<Result<_, _>>()
                .map_err(T::Error::into)
        } else {
            Err(ConvertError::UnexpectedKind {
                expected: OnionKind::List,
                found: onion.kind(),
            })
        }
    }
}

macro_rules! impl_try_from_map {
    ($K:ty, $key:ident => $expr:expr) => {
        #[cfg(feature = "alloc")]
        impl<'src, T> TryFrom<Onion<'src>> for BTreeMap<$K, T>
        where
            T: TryFrom<Onion<'src>>,
            T::Error: Into<ConvertError<'src>>,
        {
            type Error = ConvertError<'src>;

            fn try_from(onion: Onion<'src>) -> Result<Self, Self::Error> {
                if let Map(map) = onion {
                    map
                        .into_iter()
                        .map(|($key, v)| Ok(($expr, v.try_into()?)))
                        .collect::<Result<_, _>>()
                        .map_err(T::Error::into)
                } else {
                    Err(ConvertError::UnexpectedKind {
                        expected: OnionKind::Map,
                        found: onion.kind(),
                    })
                }
            }
        }
    };
}

impl_try_from_map!(Cow<'src, str>, k => k);
impl_try_from_map!(String, k => k.into_owned());
