use crate::{Error, ErrorKind, Result, Span};
use crate::lexer::Lexer;
use crate::token::{Token, TokenKind};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;

/// A lazy-lexed, zero-copy stream of tokens over a string.
///
/// The lifetime `'src` ties borrowed strings to the source string.
pub(super) struct TokenStream<'src> {
    lexer: Lexer<'src>,
    prev: Option<Token<'src>>,
    peeked: Option<Token<'src>>,
}

/// Represents a type that can be parsed from a [`TokenStream`].
pub(super) trait Parse<'src>: Sized {
    /// Parses this type from `stream`.
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self>;
}

impl<'src> TokenStream<'src> {
    /// Constructs a new [`TokenStream`] over `src`.
    pub fn new (src: &'src str) -> Self {
        Self {
            lexer: Lexer::new(src),
            prev: None,
            peeked: None,
        }
    }

    /// Returns the next [`Token`] without advancing the stream. Returns [`Err`]
    /// if the stream has been exhausted or an error occurs while lexing.
    ///
    /// This method takes `&mut self` to support lazy-lexing.
    pub fn peek(&mut self) -> Result<'src, Token<'src>> {
        if let Some(token) = self.peeked {
            Ok(token)
        } else {
            let token = self.lexer.next()?;
            self.peeked = Some(token);
            Ok(token)
        }
    }

    /// Advances this stream forward, returning the next [`Token`] in the stream.
    ///
    /// This method may return [`Err`] for the same reasons as [`Self::peek`].
    pub fn advance(&mut self) -> Result<'src, Token<'src>> {
        let token = self.peek()?;
        self.peeked = None;
        self.prev = Some(token);
        Ok(token)
    }

    /// Advances this stream forward and returns the next [`Token`] in the stream
    /// if it matches `kind`. Returns [`Err`] if the found token does not match
    /// `kind`, or for the same reasons as [`Self::peek`].
    #[allow(dead_code)]
    pub fn expect(&mut self, kind: TokenKind) -> Result<'src, Token<'src>> {
        let token = self.peek()?;

        if token.kind == kind {
            self.advance()
        } else {
            #[cfg(feature = "alloc")]
            let lexeme = Cow::Borrowed(token.lexeme);
            #[cfg(not(feature = "alloc"))]
            let lexeme = token.lexeme;
            Err(self.error(ErrorKind::UnexpectedToken(lexeme)))
        }
    }

    /// Returns whether the next [`Token`] in the stream matches `kind`.
    #[allow(dead_code)]
    pub fn check(&mut self, kind: TokenKind) -> bool {
        self.peek().is_ok_and(|t| t.kind == kind)
    }

    /// Advances the stream if the next [`Token`] matches `kind`, returning
    /// whether it did.
    #[allow(dead_code)]
    pub fn advance_if(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance().is_ok()
        } else {
            false
        }
    }

    /// Parses a value of type `P` from this stream.
    pub fn parse<P: Parse<'src>>(&mut self) -> Result<'src, P> {
        P::parse(self)
    }
}

impl<'src> TokenStream<'src> {
    /// Returns the [`Span`] of the most recently lexed [`Token`], or
    /// a zero-width span at the offset `0` if none exist.
    pub fn span(&self) -> Span {
        if let Some(token) = self.peeked {
            token.span
        } else if let Some(token) = self.prev {
            token.span
        } else {
            Span::at(0)
        }
    }

    /// Constructs an [`Error`] with `kind` and the [`Span`] of the most
    /// recently lexed [`Token`].
    pub fn error(&self, kind: ErrorKind<'src>) -> Error<'src> {
        Error { span: self.span(), kind }
    }
}
