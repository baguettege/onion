use super::Onion::{self, *};

impl PartialEq for Onion<'_> {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Null, Null) => true,
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a.to_bits() == b.to_bits(),
            (Bool(a), Bool(b)) => a == b,
            (Char(a), Char(b)) => a == b,

            (Str(a), Str(b)) => a == b,

            #[cfg(feature = "alloc")]
            (List(a), List(b)) => a == b,
            #[cfg(feature = "alloc")]
            (Map(a), Map(b)) => a == b,

            _ => false,
        }
    }
}

impl Eq for Onion<'_> {}
