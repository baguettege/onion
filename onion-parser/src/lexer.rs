mod stream;
mod scan;

use self::stream::CharStream;
use crate::Result;
use crate::token::Token;

/// A zero-copy lexer.
///
/// The lifetime `'src` ties borrowed strings to the source string.
pub(crate) struct Lexer<'src> {
    stream: CharStream<'src>,
}

impl<'src> Lexer<'src> {
    /// Constructs a new [`Lexer`] over `src`.
    pub fn new(src: &'src str) -> Self {
        Self { stream: CharStream::new(src) }
    }

    /// Lexes and returns the next [`Token`].
    pub fn next(&mut self) -> Result<'src, Token<'src>> {
        scan::token(&mut self.stream)
    }
}
