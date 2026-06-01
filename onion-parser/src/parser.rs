mod stream;

use self::stream::{Parse, TokenStream};
use crate::{ErrorKind, Result};
use crate::token::TokenKind::*;
use onion_core::Onion;

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;

/// Parses `src` into an [`Onion`].
///
/// # Errors
///
/// Returns [`Err`] if `src` is not valid Onion syntax.
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "alloc")]
/// # extern crate alloc;
///
/// use onion_core::Onion;
/// use onion_parser::parse;
/// # #[cfg(feature = "alloc")]
/// use alloc::vec::Vec;
///
/// let onion = parse("42").unwrap();
/// # #[cfg(feature = "alloc")]
/// let list: Vec<Onion> = parse("[1, 2, 3]").unwrap().try_into().unwrap();
/// ```
#[inline]
pub fn parse(src: &'_ str) -> Result<'_, Onion<'_>> {
    TokenStream::new(src).parse::<Onion>()
}

impl<'src> Parse<'src> for Onion<'src> {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        let token = stream.peek()?;

        match token.kind {
            Null => stream.parse::<()>().map(Onion::from),
            Int(_) => stream.parse::<i64>().map(Onion::from),
            Float(_) => stream.parse::<f64>().map(Onion::from),
            Bool(_) => stream.parse::<bool>().map(Onion::from),
            Char(_) => stream.parse::<char>().map(Onion::from),

            #[cfg(feature = "alloc")]
            Str(_) => stream.parse::<Cow<str>>().map(Onion::from),
            #[cfg(not(feature = "alloc"))]
            Str(_) => stream.parse::<&str>().map(Onion::from),

            #[cfg(feature = "alloc")]
            LBrack => stream.parse::<Vec<Onion>>().map(Onion::from),
            #[cfg(feature = "alloc")]
            LBrace => stream.parse::<BTreeMap<Cow<str>, Onion>>().map(Onion::from),

            #[cfg(feature = "alloc")]
            _ => Err(stream.error(ErrorKind::UnexpectedToken(Cow::Borrowed(token.lexeme)))),
        }
    }
}

macro_rules! extract {
    ($stream:expr, $pat:pat => $expr:expr) => {
        {
            let __token = $stream.peek()?;
            match __token.kind {
                $pat => {
                    $stream.advance()?;
                    Ok($expr)
                }
            #[cfg(feature = "alloc")]
            _ => Err($stream.error(ErrorKind::UnexpectedToken(Cow::Borrowed(__token.lexeme)))),
            #[cfg(not(feature = "alloc"))]
            _ => Err($stream.error(ErrorKind::UnexpectedToken(__token.lexeme))),
            }
        }
    };
}

impl<'src> Parse<'src> for () {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Null => ())
    }
}

impl<'src> Parse<'src> for i64 {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Int(v) => v)
    }
}

impl<'src> Parse<'src> for f64 {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Float(v) => v)
    }
}

impl<'src> Parse<'src> for bool {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Bool(v) => v)
    }
}

impl<'src> Parse<'src> for char {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Char(v) => v)
    }
}

#[cfg(feature = "alloc")]
impl<'src> Parse<'src> for Cow<'src, str> {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Str(v) => Cow::Borrowed(v))
    }
}

#[cfg(not(feature = "alloc"))]
impl<'src> Parse<'src> for &'src str {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        extract!(stream, Str(v) => v)
    }
}

#[cfg(feature = "alloc")]
impl<'src> Parse<'src> for Vec<Onion<'src>> {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        stream.expect(LBrack)?;

        let mut list = Self::new();
        if !stream.check(RBrack) {
            loop {
                list.push(stream.parse()?);
                if !stream.advance_if(Comma) { break; }
                if stream.check(RBrack) { break; }
            }
        }

        stream.expect(RBrack)?;
        Ok(list)
    }
}

#[cfg(feature = "alloc")]
impl<'src> Parse<'src> for BTreeMap<Cow<'src, str>, Onion<'src>> {
    fn parse(stream: &mut TokenStream<'src>) -> Result<'src, Self> {
        stream.expect(LBrace)?;

        let mut map = Self::new();
        if !stream.check(RBrace) {
            loop {
                let k = extract!(stream, Ident(v) => Cow::Borrowed(v))?;
                stream.expect(Colon)?;
                let v = stream.parse()?;
                map.insert(k, v);

                if !stream.advance_if(Comma) { break; }
                if stream.check(RBrace) { break; }
            }
        }

        stream.expect(RBrace)?;
        Ok(map)
    }
}
