use super::ir::Onion::{self, *};
use proc_macro2::TokenStream;
use quote::quote;

#[cfg(feature = "alloc")]
use std::collections::BTreeMap;

/// Expands `onion` into a [`TokenStream`] constructing an equivalent
/// `onion_core::Onion` value.
pub fn expand(onion: Onion) -> TokenStream {
    let onion = onion.expand();

    #[cfg(feature = "alloc")]
    let imports = quote! {
        use ::onion::Onion as __Onion;
        #[allow(unused_imports)]
        use ::onion::__private::{
            Cow as __Cow,
            vec as __vec,
            BTreeMap as __BTreeMap,
        };
    };
    #[cfg(not(feature = "alloc"))]
    let imports = quote! {
        use ::onion::Onion as __Onion;
    };

    quote! {
        {
            #imports
            #onion
        }
    }
}

/// Represents a type that can be expanded into a [`TokenStream`].
trait Expand {
    fn expand(self) -> TokenStream;
}

impl Expand for Onion {
    fn expand(self) -> TokenStream {
        match self {
            Null => ().expand(),
            Int(v) => v.expand(),
            Float(v) => v.expand(),
            Bool(v) => v.expand(),
            Char(v) => v.expand(),
            Str(v) => v.expand(),
            #[cfg(feature = "alloc")]
            List(v) => v.expand(),
            #[cfg(feature = "alloc")]
            Map(v) => v.expand(),
        }
    }
}

impl Expand for () {
    fn expand(self) -> TokenStream {
        quote! { __Onion::Null }
    }
}

impl Expand for i64 {
    fn expand(self) -> TokenStream {
        quote! { __Onion::Int(#self) }
    }
}

impl Expand for f64 {
    fn expand(self) -> TokenStream {
        let bits = self.to_bits();
        quote! { __Onion::Float(f64::from_bits(#bits)) }
    }
}

impl Expand for bool {
    fn expand(self) -> TokenStream {
        quote! { __Onion::Bool(#self) }
    }
}

impl Expand for char {
    fn expand(self) -> TokenStream {
        quote! { __Onion::Char(#self) }
    }
}

#[cfg(feature = "alloc")]
impl Expand for String {
    fn expand(self) -> TokenStream {
        let s = self.as_str();
        quote! { __Onion::Str(__Cow::Borrowed(#s)) }
    }
}

#[cfg(not(feature = "alloc"))]
impl Expand for String {
    fn expand(self) -> TokenStream {
        let s = self.as_str();
        quote! { __Onion::Str(#s) }
    }
}

#[cfg(feature = "alloc")]
impl Expand for Vec<Onion> {
    fn expand(self) -> TokenStream {
        let items = self
            .into_iter()
            .map(Onion::expand);
        quote! { __Onion::List(__vec![#(#items),*]) }
    }
}

#[cfg(feature = "alloc")]
impl Expand for BTreeMap<String, Onion> {
    fn expand(self) -> TokenStream {
        let entries = self
            .into_iter()
            .map(|(k, v)| {
                let k = quote! { __Cow::Borrowed(#k) };
                let v = v.expand();
                quote! { (#k, #v) }
            });
        quote! { __Onion::Map(__BTreeMap::from_iter([#(#entries),*])) }
    }
}
