mod onion;

use proc_macro::TokenStream;

/// Constructs an [`Onion`] value using Onion syntax.
///
/// # Examples
///
/// ```no_run
/// use onion_macros::onion;
///
/// # #[cfg(feature = "alloc")]
/// let value = onion! {
///     {
///         foo: "bar",
///         baz: 3.14,
///         list: [null, 1, true, 'c'],
///     }
/// };
/// ```
#[proc_macro]
pub fn onion(input: TokenStream) -> TokenStream {
    onion::parse(input.into())
        .map(onion::expand)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(IntoOnion, attributes(onion))]
pub fn into_onion(_input: TokenStream) -> TokenStream {
    todo!()
}

#[proc_macro_derive(FromOnion, attributes(onion))]
pub fn from_onion(_input: TokenStream) -> TokenStream {
    todo!()
}
