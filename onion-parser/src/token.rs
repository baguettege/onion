use crate::Span;

/// The kind of token lexed from source text.
///
/// The lifetime `'src` ties borrowed strings to the source string.
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TokenKind<'src> {
    Null,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(&'src str),

    /// An identifier, used in map keys.
    Ident(&'src str),

    LBrack,
    RBrack,
    LBrace,
    RBrace,

    Comma,
    Colon,
}

/// The kind of token lexed from source text.
///
/// The lifetime `'src` ties borrowed strings to the source string.
#[cfg(not(feature = "alloc"))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum TokenKind<'src> {
    Null,
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(&'src str),
}

/// A token lexed from source text, with its [`Span`] and raw lexeme.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Token<'src> {
    pub kind: TokenKind<'src>,
    pub lexeme: &'src str,
    pub span: Span,
}
