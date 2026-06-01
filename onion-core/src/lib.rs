#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

mod onion;
mod convert;

pub use onion::{Onion, OnionKind};
pub use convert::ConvertError;
