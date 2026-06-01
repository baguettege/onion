mod onion;
mod derive;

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

/// Derives `From<Self> for Onion` for the annotated type.
///
/// # Examples
///
/// ```no_run
/// use onion_macros::IntoOnion;
///
/// #[derive(IntoOnion)]
/// struct Point {
///     x: i64,
///     y: i64,
///     z: i64,
/// }
///
/// // borrow from the source string
/// #[derive(IntoOnion)]
/// #[onion(borrow('src))]
/// struct Foo<'src> {
///     s: &'src str,
/// }
///
/// fn main() {
///     let p = Point { x: 1, y: 2, z: 3 };
///     let onion = p.into();
/// }
/// ```
#[cfg(feature = "alloc")]
#[proc_macro_derive(IntoOnion, attributes(onion))]
pub fn into_onion(input: TokenStream) -> TokenStream {
    derive(input, derive::expand_into)
}

/// Derives `TryFrom<Onion> for Self` for the annotated type.
///
/// # Examples
///
/// ```no_run
/// use onion_macros::{FromOnion, onion};
///
/// #[derive(FromOnion)]
/// struct Point {
///     x: i64,
///     y: i64,
///     z: i64,
/// }
///
/// // borrow from the source string
/// #[derive(FromOnion)]
/// #[onion(borrow('src))]
/// struct Foo<'src> {
///     s: &'src str,
/// }
///
/// fn main() {
///     # #[cfg(feature = "alloc")]
///     let onion = onion! {
///         {
///             x: 1,
///             y: 2,
///             z: 3,
///         }
///     };
///     # #[cfg(feature = "alloc")]
///     let p: Point = onion.try_into().unwrap();
/// }
/// ```
#[cfg(feature = "alloc")]
#[proc_macro_derive(FromOnion, attributes(onion))]
pub fn from_onion(input: TokenStream) -> TokenStream {
    derive(input, derive::expand_from)
}

/// Parses `input`, expands with `expand`, and returns the resulting [`TokenStream`].
#[cfg(feature = "alloc")]
fn derive<F>(input: TokenStream, expand: F) -> TokenStream
where
    F: FnOnce(derive::Input) -> proc_macro2::TokenStream,
{
    derive::parse(input.into())
        .map(expand)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
