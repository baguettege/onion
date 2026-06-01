pub struct Input {
    pub attrs: InputAttrs,
    pub ident: syn::Ident,
    pub generics: syn::Generics,
    pub data: Data,
}

pub struct InputAttrs {
    /// `#[onion(borrow('src))`
    pub borrow: Option<syn::Lifetime>,
}

pub enum Data {
    Struct(Struct),
}

pub struct Struct {
    pub fields: Fields,
}

pub enum Fields {
    Named(Vec<NamedField>),
    Unnamed(Vec<UnnamedField>),
    Unit,
}

pub struct NamedField {
    pub ident: syn::Ident,
}

pub struct UnnamedField;
