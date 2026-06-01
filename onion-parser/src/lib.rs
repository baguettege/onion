#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod span;
mod error;
mod token;
mod lexer;
mod parser;

pub use span::Span;
pub use error::{ErrorKind, Error, Result};
pub use parser::parse;
