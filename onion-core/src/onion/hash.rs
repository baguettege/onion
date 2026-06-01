use super::Onion::{self, *};

use core::hash::{Hash, Hasher};

impl Hash for Onion<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);

        match self {
            Null => {}
            Int(v) => v.hash(state),
            Float(v) => v.to_bits().hash(state),
            Bool(v) => v.hash(state),
            Char(v) => v.hash(state),

            Str(v) => v.hash(state),

            #[cfg(feature = "alloc")]
            List(v) => v.hash(state),
            #[cfg(feature = "alloc")]
            Map(v) => v.hash(state),
        }
    }
}
