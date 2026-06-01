use self::OnionKind::*;
use super::Onion;
use core::fmt::{Display, Formatter};

/// The kind of [`Onion`] value, without the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OnionKind {
    Null,
    Int,
    Float,
    Bool,
    Char,

    Str,

    #[cfg(feature = "alloc")]
    List,
    #[cfg(feature = "alloc")]
    Map,
}

impl Onion<'_> {
    /// Returns the [`OnionKind`] of this value.
    pub fn kind(&self) -> OnionKind {
        match self {
            Onion::Null => Null,
            Onion::Int(_) => Int,
            Onion::Float(_) => Float,
            Onion::Bool(_) => Bool,
            Onion::Char(_) => Char,

            Onion::Str(_) => Str,

            #[cfg(feature = "alloc")]
            Onion::List(_) => List,
            #[cfg(feature = "alloc")]
            Onion::Map(_) => Map,
        }
    }
}

impl Display for OnionKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", match self {
            Null => "null",
            Int => "int",
            Float => "float",
            Bool => "bool",
            Char => "char",

            Str => "str",

            #[cfg(feature = "alloc")]
            List => "list",
            #[cfg(feature = "alloc")]
            Map => "map",
        })
    }
}
