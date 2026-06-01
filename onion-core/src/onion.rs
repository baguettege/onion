mod eq;
mod hash;
mod ord;
mod display;
mod kind;
mod into_owned;

pub use kind::OnionKind;

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// The core data type of the Onion format.
///
/// The lifetime `'src` ties borrowed data to its source.
///
/// # Examples
///
/// ```
/// use onion_core::Onion;
///
/// let null = Onion::Null;
/// let int = Onion::Int(64);
///
/// let string: Onion = "hello, onion!".into();
/// # #[cfg(feature = "alloc")]
/// let list: Onion = vec![1, 2, 3].into();
///
/// let float: f64 = Onion::Float(3.14).try_into().unwrap();
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "alloc"), derive(Copy))]
pub enum Onion<'src> {
    /// Represents the absence of a value.
    Null,
    /// A 64-bit signed integer.
    Int(i64),
    /// A 64-bit float. NaN is valid, but equality and ordering use bitwise comparison.
    Float(f64),
    /// A boolean value.
    Bool(bool),
    /// A Unicode scalar value.
    Char(char),

    /// A UTF-8 string.
    #[cfg(feature = "alloc")]
    Str(Cow<'src, str>),
    /// A UTF-8 string, borrowed from the source.
    #[cfg(not(feature = "alloc"))]
    Str(&'src str),

    /// An ordered sequence of values.
    #[cfg(feature = "alloc")]
    List(Vec<Onion<'src>>),
    /// A map of string keys to values, where keys are sorted.
    #[cfg(feature = "alloc")]
    Map(BTreeMap<Cow<'src, str>, Onion<'src>>),
}
