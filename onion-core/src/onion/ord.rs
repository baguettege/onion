use super::Onion::{self, *};
use core::cmp::Ordering;

fn discriminant(onion: &Onion) -> u8 {
    match onion {
        Null => 0,
        Int(_) => 1,
        Float(_) => 2,
        Bool(_) => 3,
        Char(_) => 4,
        
        Str(_) => 5,
        
        #[cfg(feature = "alloc")]
        List(_) => 6,
        #[cfg(feature = "alloc")]
        Map(_) => 7,
    }
}

impl PartialOrd for Onion<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Int(a), Int(b)) => a.partial_cmp(b),
            (Float(a), Float(b)) => Some(a.total_cmp(b)),
            (Bool(a), Bool(b)) => a.partial_cmp(b),
            (Char(a), Char(b)) => a.partial_cmp(b),

            (Str(a), Str(b)) => a.partial_cmp(b),

            #[cfg(feature = "alloc")]
            (List(a), List(b)) => a.partial_cmp(b),
            #[cfg(feature = "alloc")]
            (Map(a), Map(b)) => a.partial_cmp(b),

            _ => discriminant(self).partial_cmp(&discriminant(other)),
        }
    }
}

impl Ord for Onion<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Int(a), Int(b)) => a.cmp(b),
            (Float(a), Float(b)) => a.total_cmp(b),
            (Bool(a), Bool(b)) => a.cmp(b),
            (Char(a), Char(b)) => a.cmp(b),

            (Str(a), Str(b)) => a.cmp(b),

            #[cfg(feature = "alloc")]
            (List(a), List(b)) => a.cmp(b),
            #[cfg(feature = "alloc")]
            (Map(a), Map(b)) => a.cmp(b),

            _ => discriminant(self).cmp(&discriminant(other)),
        }
    }
}
