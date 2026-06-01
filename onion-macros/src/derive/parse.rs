use super::ir::*;
use proc_macro2::TokenStream;
use syn::{Error, Result};

pub fn parse(input: TokenStream) -> Result<Input> {
    Input::from_syn(syn::parse2(input)?)
}

/// Represents a type that can be converted from a [`syn`] type.
trait FromSyn: Sized {
    type Syn;

    fn from_syn(syn: Self::Syn) -> Result<Self>;
}

impl FromSyn for Input {
    type Syn = syn::DeriveInput;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        Ok(Self {
            attrs: InputAttrs::from_syn(syn.attrs)?,
            ident: syn.ident,
            generics: syn.generics,
            data: Data::from_syn(syn.data)?,
        })
    }
}

impl FromSyn for InputAttrs {
    type Syn = Vec<syn::Attribute>;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        let mut borrow = None;

        for attr in syn {
            if !attr.path().is_ident("onion") {
                continue;
            }

            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("borrow") {
                    let content;
                    syn::parenthesized!(content in meta.input);

                    let lifetime: syn::Lifetime = content.parse()?;
                    borrow = Some(lifetime);
                }

                Ok(())
            })?;
        }

        Ok(Self { borrow })
    }
}

impl FromSyn for Data {
    type Syn = syn::Data;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        match syn {
            syn::Data::Struct(v) => Ok(Self::Struct(Struct::from_syn(v)?)),
            syn::Data::Enum(v) => Err(Error::new_spanned(
                v.enum_token,
                "enums are not supported",
            )),
            syn::Data::Union(v) => Err(Error::new_spanned(
                v.union_token,
                "unions are not supported",
            )),
        }
    }
}

impl FromSyn for Struct {
    type Syn = syn::DataStruct;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        Ok(Self { fields: Fields::from_syn(syn.fields)? })
    }
}

impl FromSyn for Fields {
    type Syn = syn::Fields;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        match syn {
            syn::Fields::Named(v) => Ok(Self::Named(v
                .named
                .into_iter()
                .map(NamedField::from_syn)
                .collect::<Result<_>>()?)),
            syn::Fields::Unnamed(v) => Ok(Self::Unnamed(v
                .unnamed
                .into_iter()
                .map(UnnamedField::from_syn)
                .collect::<Result<_>>()?)),
            syn::Fields::Unit => Ok(Self::Unit),
        }
    }
}

impl FromSyn for NamedField {
    type Syn = syn::Field;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        assert!(syn.ident.is_some(), "`NamedField::from_syn` called on unnamed field");
        Ok(Self { ident: syn.ident.unwrap() })
    }
}

impl FromSyn for UnnamedField {
    type Syn = syn::Field;

    fn from_syn(syn: Self::Syn) -> Result<Self> {
        assert!(syn.ident.is_none(), "`NamedField::from_syn` called on unnamed field");
        Ok(Self)
    }
}
