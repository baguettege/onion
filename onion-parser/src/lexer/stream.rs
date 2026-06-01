use crate::{Span, ErrorKind, Error, Result};

/// A zero-copy stream of characters.
///
/// The lifetime `'src` ties borrowed strings to the source string.
pub(super) struct CharStream<'src> {
    src: &'src str,
    /// The byte offset into `src`, always aligned at a valid UTF-8 boundary.
    offset: usize,
}

impl<'src> CharStream<'src> {
    /// Constructs a new [`CharStream`] over `src`.
    pub fn new(src: &'src str) -> Self {
        Self { src, offset: 0 }
    }

    /// Returns the [`char`] `n` ahead of the current character, without
    /// advancing the stream. Returns [`None`] if the stream has less than `n`
    /// characters left.
    pub fn ahead(&self, n: usize) -> Option<char> {
        self.src[self.offset..].chars().nth(n)
    }

    /// Returns the next [`char`] without advancing the stream. Returns [`None`] if the
    /// stream has been exhausted.
    pub fn peek(&self) -> Option<char> {
        self.ahead(0)
    }

    /// Returns whether the current character matches `c`.
    pub fn check(&self, c: char) -> bool {
        self.peek().is_some_and(|ch| ch == c)
    }

    /// Advances the stream and returns the consumed [`char`]. Returns [`None`] if the
    /// stream has been exhausted.
    pub fn advance(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.offset += c.len_utf8();
        Some(c)
    }

    /// Advances the stream and returns the consumed [`char`] if it matches `c`.
    /// Returns [`Err`] if the next char does not match or the stream is exhausted.
    pub fn expect(&mut self, c: char) -> Result<'src, char> {
        match self.peek() {
            Some(ch) if ch == c => {
                self.advance();
                Ok(ch)
            }
            Some(ch) => Err(Error {
                span: Span::new(self.offset, self.offset + ch.len_utf8()),
                kind: ErrorKind::UnexpectedChar(ch),
            }),
            None => Err(Error {
                span: Span::at(self.offset),
                kind: ErrorKind::UnexpectedEof,
            }),
        }
    }

    /// Runs `f` with this [`CharStream`] and returns a slice over the source
    /// string that was consumed and the value returned by `f`.
    pub fn consume<F, R>(&mut self, f: F) -> (&'src str, R)
    where
        F: FnOnce(&mut Self) -> R,
    {
        let start = self.offset;

        let value = f(self);
        let s = &self.src[start..self.offset];

        (s, value)
    }

    /// Advances the stream whilst `predicate` holds, returning a slice
    /// over the source string that was consumed.
    pub fn advance_while<P>(&mut self, predicate: P) -> &'src str
    where
        P: Fn(char) -> bool,
    {
        self.consume(|s| {
            while matches!(s.peek(), Some(c) if predicate(c)) {
                s.advance();
            }
        }).0
    }

    /// Runs `f` with this [`CharStream`] and returns the span over the source
    /// string that was consumed and the value returned by `f`.
    pub fn spanned<F, R>(&mut self, f: F) -> (Span, R)
    where
        F: FnOnce(&mut Self) -> R,
    {
        let start = self.offset;

        let value = f(self);
        let span = Span::new(start, self.offset);

        (span, value)
    }
}

impl<'src> CharStream<'src> {
    /// Returns the [`Span`] of the current character, or a zero-width [`Span`]
    /// at the current offset if the stream is exhausted.
    pub fn span(&self) -> Span {
        match self.peek() {
            Some(c) => Span::new(self.offset, self.offset + c.len_utf8()),
            None => Span::at(self.offset)
        }
    }

    /// Constructs an [`Error`] with `kind` and the [`Span`] of the current character.
    pub fn error(&self, kind: ErrorKind<'src>) -> Error<'src> {
        Error { span: self.span(), kind }
    }
}
