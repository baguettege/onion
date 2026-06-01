use super::ir::Onion::{self, *};
use proc_macro2::TokenStream;
use syn::parse::{ParseStream, Parser, Parse as SynParse};
use syn::{Result, Error, Ident, LitBool, LitChar, LitFloat, LitInt, LitStr};

#[cfg(feature = "alloc")]
use std::vec::Vec;
#[cfg(feature = "alloc")]
use std::collections::BTreeMap;
#[cfg(feature = "alloc")]
use syn::punctuated::Punctuated;
#[cfg(feature = "alloc")]
use syn::token::{Brace, Bracket};
#[cfg(feature = "alloc")]
use syn::{bracketed, braced, Token};

pub fn parse(input: TokenStream) -> Result<Onion> {
    Parser::parse2(|input: ParseStream| input.parse::<Onion>(), input)
}

impl SynParse for Onion {
    fn parse(input: ParseStream) -> Result<Self> {
        <Onion as Parse>::parse(input)
    }
}

/// Represents a type that can be parsed from a [`ParseStream`].
///
/// This is used over [`SynParse`] to allow implementations on foreign types.
trait Parse: Sized {
    /// Equivalent to [`SynParse::parse`].
    fn parse(input: ParseStream) -> Result<Self>;
}

impl Parse for Onion {
    fn parse(input: ParseStream) -> Result<Self> {
        let lookahead = input.lookahead1();

        if lookahead.peek(Ident) {
            return <()>::parse(input).map(|()| Null);
        } else if lookahead.peek(LitInt) {
            return i64::parse(input).map(Int);
        } else if lookahead.peek(LitFloat) {
            return f64::parse(input).map(Float);
        } else if lookahead.peek(LitBool) {
            return bool::parse(input).map(Bool);
        } else if lookahead.peek(LitChar) {
            return char::parse(input).map(Char);
        } else if lookahead.peek(LitStr) {
            return String::parse(input).map(Str);
        }

        #[cfg(feature = "alloc")]
        if lookahead.peek(Bracket) {
            return Vec::<Onion>::parse(input).map(List);
        } else if lookahead.peek(Brace) {
            return BTreeMap::<String, Onion>::parse(input).map(Map);
        }

        Err(lookahead.error())
    }
}

impl Parse for () {
    fn parse(input: ParseStream) -> Result<Self> {
        let ident: Ident = input.parse()?;

        if ident == "null" {
            Ok(())
        } else {
            Err(Error::new_spanned(ident, "expected `null`"))
        }
    }
}

impl Parse for i64 {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitInt = input.parse()?;
        lit.base10_parse::<Self>()
    }
}

impl Parse for f64 {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitFloat = input.parse()?;
        lit.base10_parse::<Self>()
    }
}

impl Parse for bool {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitBool = input.parse()?;
        Ok(lit.value)
    }
}

impl Parse for char {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitChar = input.parse()?;
        Ok(lit.value())
    }
}

impl Parse for String {
    fn parse(input: ParseStream) -> Result<Self> {
        let lit: LitStr = input.parse()?;
        Ok(lit.value())
    }
}

#[cfg(feature = "alloc")]
impl Parse for Vec<Onion> {
    fn parse(input: ParseStream) -> Result<Self> {
        let content;
        bracketed!(content in input);
        let items = Punctuated::<Onion, Token![,]>::parse_terminated(&content)?;
        Ok(Self::from_iter(items))
    }
}

#[cfg(feature = "alloc")]
impl Parse for BTreeMap<String, Onion> {
    fn parse(input: ParseStream) -> Result<Self> {
        struct Kv {
            key: String,
            value: Onion,
        }

        impl SynParse for Kv {
            fn parse(input: ParseStream) -> Result<Self> {
                let key = input.parse::<Ident>()?.to_string();
                let _ = input.parse::<Token![:]>()?;
                let value = input.parse::<Onion>()?;
                Ok(Self { key, value })
            }
        }

        let content;
        braced!(content in input);
        let entries = Punctuated::<Kv, Token![,]>::parse_terminated(&content)?;

        let entries = entries
            .into_iter()
            .map(|kv| (kv.key, kv.value));
        Ok(Self::from_iter(entries))
    }
}
