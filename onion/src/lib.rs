#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

pub use onion_core::*;
#[cfg(feature = "parser")]
pub use onion_parser::{
    Span,
    ErrorKind as ParseErrorKind,
    Error as ParseError,
    Result as ParseResult,
    parse,
};
#[cfg(feature = "macros")]
pub use onion_macros::*;

#[doc(hidden)]
pub mod __private {
    #[cfg(feature = "alloc")]
    pub use alloc::borrow::Cow;
    #[cfg(feature = "alloc")]
    pub use alloc::vec::Vec;
    #[cfg(feature = "alloc")]
    pub use alloc::vec;
    #[cfg(feature = "alloc")]
    pub use alloc::collections::BTreeMap;
}
