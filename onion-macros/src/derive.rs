#![cfg(feature = "alloc")]

mod ir;
mod parse;
mod into;
mod from;

pub use ir::Input;
pub use parse::parse;
pub use into::expand as expand_into;
pub use from::expand as expand_from;
