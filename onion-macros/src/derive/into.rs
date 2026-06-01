use super::ir::*;
use proc_macro2::TokenStream;
use quote::quote;

/// Expands `input` into a [`TokenStream`] deriving `From<Self> for Onion`.
pub fn expand(input: Input) -> TokenStream {
    input.expand()
}

/// Represents a type that can be expanded into a [`TokenStream`].
trait Expand {
    fn expand(self) -> TokenStream;
}

impl Expand for Input {
    fn expand(self) -> TokenStream {
        let borrow = self
            .attrs
            .borrow
            .unwrap_or_else(|| syn::parse_quote!('_));
        let ident = self.ident;
        let (impl_generics, ty_generics, where_clause) = self.generics.split_for_impl();
        let body = self.data.expand();

        let imports = quote! {
            use ::onion::Onion as __Onion;
            #[allow(unused_imports)]
            use ::onion::__private::{
                Cow as __Cow,
                vec as __vec,
                BTreeMap as __BTreeMap,
            };
            use ::core::convert::From as __From;
        };

        let imp = quote! {
            impl #impl_generics __From<#ident #ty_generics> for __Onion<#borrow> #where_clause {
                fn from(__value: #ident #ty_generics) -> Self {
                    #body
                }
            }
        };

        quote! {
            const _: () = {
                #imports
                #imp
            };
        }
    }
}

impl Expand for Data {
    fn expand(self) -> TokenStream {
        match self {
            Self::Struct(v) => v.expand(),
        }
    }
}

impl Expand for Struct {
    fn expand(self) -> TokenStream {
        match &self.fields {
            Fields::Named(_) => {
                let fields = self.fields.expand();
                quote! { Self::Map(__BTreeMap::from_iter([#fields])) }
            }
            Fields::Unnamed(_) => {
                let fields = self.fields.expand();
                quote! { Self::List(__vec![#fields]) }
            }
            Fields::Unit => {
                quote! {
                    #[allow(unused_variables)]
                    let __value = __value;
                    Self::Null
                }
            }
        }
    }
}

impl Expand for Fields {
    fn expand(self) -> TokenStream {
        match self {
            Fields::Named(f) => {
                let fields = f
                    .into_iter()
                    .map(|f| {
                        let field = f.ident.to_string();
                        let ident = f.ident;
                        quote! { (__Cow::Borrowed(#field), __Onion::from(__value.#ident)) }
                    });
                quote! { #(#fields),* }
            }
            Fields::Unnamed(f) => {
                let fields = (0..f.len())
                    .map(|i| {
                        let index = syn::Index::from(i);
                        quote! { __Onion::from(__value.#index) }
                    });
                quote! { #(#fields),* }
            }
            Fields::Unit => quote! {},
        }
    }
}
