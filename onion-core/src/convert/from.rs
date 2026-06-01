use crate::Onion;

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

macro_rules! impl_from {
    ($(#[$meta:meta])? $T:ty, $value:ident => $expr:expr) => {
        $(#[$meta])?
        impl<'src> From<$T> for Onion<'src> {
            fn from($value: $T) -> Self {
                $expr
            }
        }
    };
}

impl_from!((), _v => Onion::Null);
impl_from!(i64, v => Onion::Int(v));
impl_from!(f64, v => Onion::Float(v));
impl_from!(bool, v => Onion::Bool(v));
impl_from!(char, v => Onion::Char(v));

impl_from!(#[cfg(feature = "alloc")] Cow<'src, str>, v => Onion::Str(v));
impl_from!(#[cfg(feature = "alloc")] &'src str, v => Onion::Str(Cow::Borrowed(v)));
impl_from!(#[cfg(feature = "alloc")] String, v => Onion::Str(Cow::Owned(v)));
impl_from!(#[cfg(not(feature = "alloc"))] &'src str, v => Onion::Str(v));

#[cfg(feature = "alloc")]
impl<'src, T> From<Vec<T>> for Onion<'src>
where
    T: Into<Onion<'src>>,
{
    fn from(vec: Vec<T>) -> Self {
        let list = vec
            .into_iter()
            .map(T::into)
            .collect();
        Onion::List(list)
    }
}

macro_rules! impl_from_map {
    ($K:ty, $key:ident => $expr:expr) => {
        #[cfg(feature = "alloc")]
        impl<'src, V> From<BTreeMap<$K, V>> for Onion<'src>
        where
            V: Into<Onion<'src>>,
        {
            fn from(map: BTreeMap<$K, V>) -> Self {
                let map = map
                    .into_iter()
                    .map(|($key, v)| ($expr, v.into()))
                    .collect();
                Onion::Map(map)
            }
        }
    };
}

impl_from_map!(Cow<'src, str>, k => k);
impl_from_map!(&'src str, k => Cow::Borrowed(k));
impl_from_map!(String, k => Cow::Owned(k));
