use super::ir::*;
use proc_macro2::TokenStream;
use quote::quote;
use syn::parse_quote;

/// Expands `input` into a [`TokenStream`] deriving `TryFrom<Onion> for Self`.
pub fn expand(input: Input) -> TokenStream {
    input.expand()
}

trait Expand {
    /// Represents a type that can be expanded into a [`TokenStream`].
    fn expand(self) -> TokenStream;
}

impl Expand for Input {
    fn expand(self) -> TokenStream {
        let ident = self.ident;
        let body = self.data.expand();

        // Inject `'__src` into `impl_generics` if no borrow lifetime was provided,
        // since `ConvertError` requires a lifetime parameter.
        let (_, ty_generics, where_clause) = self.generics.split_for_impl();
        let mut generics = self.generics.clone();
        if self.attrs.borrow.is_none() {
            generics.params.insert(0, parse_quote!('__src));
        }
        let (impl_generics, _, _) = generics.split_for_impl();

        let borrow = self
            .attrs
            .borrow
            .unwrap_or_else(|| parse_quote!('__src));

        let imports = quote! {
            use ::onion::{
                Onion as __Onion,
                ConvertError as __ConvertError,
            };
            #[allow(unused_imports)]
            use ::onion::__private::{
                Cow as __Cow,
                Vec as __Vec,
                BTreeMap as __BTreeMap,
            };
            use ::core::convert::TryFrom as __TryFrom;
            use ::core::result::Result as __Result;
        };

        let imp = quote! {
            impl #impl_generics __TryFrom<__Onion<#borrow>> for #ident #ty_generics #where_clause {
                type Error = __ConvertError<#borrow>;

                fn try_from(__onion: __Onion<#borrow>) -> __Result<Self, Self::Error> {
                    __Result::Ok({ #body })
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
                quote! {
                    let __map: __BTreeMap<__Cow<str>, __Onion> = __onion.try_into()?;
                    let mut __iter = __map.into_iter();
                    Self { #fields }
                }
            }
            Fields::Unnamed(_) => {
                let fields = self.fields.expand();
                quote! {
                    let __list: __Vec<__Onion> = __onion.try_into()?;
                    let mut __iter = __list.into_iter();
                    Self(#fields)
                }
            }
            Fields::Unit => {
                quote! {
                    #[allow(unused_variables)]
                    let __onion = __onion;
                    Self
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
                        let ident = f.ident;
                        let field = ident.to_string();

                        let value = quote! {
                            {
                                let (__k, __v) = __iter
                                    .next()
                                    .ok_or(__ConvertError::MissingField(#field))?;

                                if __k.as_ref() == #field {
                                    __v.try_into()?
                                } else {
                                    return __Result::Err(__ConvertError::UnexpectedField(__k));
                                }
                            }
                        };

                        quote! { #ident: #value }
                    });
                quote! { #(#fields),* }
            }
            Fields::Unnamed(f) => {
                let fields = (0..f.len())
                    .map(|i| {
                        let field = i.to_string();

                        quote! {
                            __iter
                                .next()
                                .ok_or(__ConvertError::MissingField(#field))?
                                .try_into()?
                        }
                    });
                quote! { #(#fields),* }
            }
            Fields::Unit => {
                quote! {}
            }
        }
    }
}
