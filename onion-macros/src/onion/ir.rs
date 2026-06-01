#[cfg(feature = "alloc")]
use std::vec::Vec;
#[cfg(feature = "alloc")]
use std::collections::BTreeMap;

/// Intermediate representation of an `onion_core::Onion` value.
pub enum Onion {
    Null,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
    #[cfg(feature = "alloc")]
    List(Vec<Onion>),
    #[cfg(feature = "alloc")]
    Map(BTreeMap<String, Onion>),
}
