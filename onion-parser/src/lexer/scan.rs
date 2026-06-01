use super::stream::CharStream;
use crate::{ErrorKind, Error, Result};
use crate::token::{Token, TokenKind};

/// Lexes the next [`Token`] from `stream`.
pub(super) fn token<'src>(stream: &mut CharStream<'src>) -> Result<'src, Token<'src>> {
    skip_trivia(stream)?;
    let (span, (lexeme, kind)) = stream.spanned(|s| s.consume(kind));
    Ok(Token { kind: kind?, lexeme, span })
}

/// Skips whitespaces and comments.
fn skip_trivia<'src>(stream: &mut CharStream<'src>) -> Result<'src, ()> {
    fn line_comment<'src>(stream: &mut CharStream<'src>) -> Result<'src, ()> {
        stream.expect('#')?;
        stream.advance_while(|c| c != '\n');
        Ok(())
    }

    fn multiline_comment<'src>(stream: &mut CharStream<'src>) -> Result<'src, ()> {
        stream.expect('/')?;
        stream.expect('*')?;

        loop {
            match (stream.peek(), stream.ahead(1)) {
                (Some('*'), Some('/')) => {
                    stream.advance();
                    stream.advance();
                    break;
                }
                (Some(_), _) => {
                    stream.advance();
                }
                (None, _) => {
                    return Err(stream.error(ErrorKind::UnexpectedEof));
                },
            }
        }

        Ok(())
    }

    loop {
        stream.advance_while(char::is_whitespace);

        match (stream.peek(), stream.ahead(1)) {
            (Some('/'), Some('*')) => multiline_comment(stream)?,
            (Some('#'), _) => line_comment(stream)?,
            _ => break,
        }
    }

    Ok(())
}

/// Lexes the next token kind.
fn kind<'src>(stream: &mut CharStream<'src>) -> Result<'src, TokenKind<'src>> {
    let c = stream
        .peek()
        .ok_or(stream.error(ErrorKind::UnexpectedEof))?;

    match c {
        _ if c.is_ascii_digit() => numeric(stream),
        '\'' => char(stream),
        '\"' => str(stream),
        #[cfg(feature = "alloc")]
        _ if c.is_ascii_alphabetic() || c == '_' => Ok(ident(stream)),
        #[cfg(feature = "alloc")]
        _ => punct(stream, c),
        #[cfg(not(feature = "alloc"))]
        _ => keyword(stream),
    }
}

/// Lexes an integer or float token.
fn numeric<'src>(stream: &mut CharStream<'src>) -> Result<'src, TokenKind<'src>> {
    let mut is_float = false;

    let (span, (s, ())) = stream.spanned(|stream| {
        stream.consume(|stream| {
            stream.advance_while(|c| c.is_ascii_digit());

            let has_fract = stream.check('.')
                && stream.ahead(1).is_some_and(|c| c.is_ascii_digit());

            if has_fract {
                is_float = true;
                stream.advance();
                stream.advance_while(|c| c.is_ascii_digit());
            }
        })
    });

    if is_float {
        match s.parse::<f64>() {
            Ok(v) => Ok(TokenKind::Float(v)),
            Err(e) => Err(Error { span, kind: ErrorKind::InvalidFloat(e) }),
        }
    } else {
        match s.parse::<i64>() {
            Ok(v) => Ok(TokenKind::Int(v)),
            Err(e) => Err(Error { span, kind: ErrorKind::InvalidInt(e) }),
        }
    }
}

/// Lexes a char token.
fn char<'src>(stream: &mut CharStream<'src>) -> Result<'src, TokenKind<'src>> {
    stream.expect('\'')?;

    let c = stream
        .advance()
        .ok_or(stream.error(ErrorKind::UnexpectedEof))?;

    stream.expect('\'')?;
    Ok(TokenKind::Char(c))
}

/// Lexes a str token.
fn str<'src>(stream: &mut CharStream<'src>) -> Result<'src, TokenKind<'src>> {
    stream.expect('"')?;
    let s = stream.advance_while(|c| c != '"');
    stream.expect('"')?;
    Ok(TokenKind::Str(s))
}

/// Lexes a keyword or identifier token.
#[cfg(feature = "alloc")]
fn ident<'src>(stream: &mut CharStream<'src>) -> TokenKind<'src> {
    let s = stream.advance_while(|c| c.is_ascii_alphanumeric() || c == '_');
    token::keyword(s).unwrap_or(TokenKind::Ident(s))
}

/// Lexes a keyword token.
#[cfg(not(feature = "alloc"))]
fn keyword<'src>(stream: &mut CharStream<'src>) -> Result<'src, TokenKind<'src>> {
    let (span, s) = stream.spanned(|stream| {
        stream.advance_while(|c| c.is_ascii_alphanumeric() || c == '_')
    });

    token::keyword(s).ok_or(Error { span, kind: ErrorKind::UnexpectedToken(s) })
}

/// Lexes a punctuation token.
#[cfg(feature = "alloc")]
fn punct<'src>(stream: &mut CharStream<'src>, c: char) -> Result<'src, TokenKind<'src>> {
    if let Some(kind) = token::punct(c) {
        stream.advance();
        Ok(kind)
    } else {
        Err(stream.error(ErrorKind::UnexpectedChar(c)))
    }
}

mod token {
    use crate::token::TokenKind::{self, *};

    /// Returns the [`TokenKind`] for a keyword, or [`None`] if `s` is not a keyword.
    pub(super) fn keyword(s: &'_ str) -> Option<TokenKind<'_>> {
        Some(match s {
            "null" => Null,
            "true" => Bool(true),
            "false" => Bool(false),

            _ => return None,
        })
    }

    /// Returns the [`TokenKind`] for a punctuation character, or [`None`] if `c`
    /// is not punctuation.
    #[cfg(feature = "alloc")]
    pub(super) fn punct<'src>(c: char) -> Option<TokenKind<'src>> {
        Some(match c {
            '{' => LBrace,
            '}' => RBrace,
            '[' => LBrack,
            ']' => RBrack,

            ':' => Colon,
            ',' => Comma,

            _ => return None,
        })
    }
}

