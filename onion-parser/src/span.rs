use core::fmt::{Display, Formatter};

/// A span over source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    start: usize,
    end: usize,
}

impl Span {
    /// Constructs a new [`Span`] from `start` to `end`.
    ///
    /// # Panics
    ///
    /// Panics if `start > end`.
    pub(crate) fn new(start: usize, end: usize) -> Self {
        assert!(start <= end, "start ({start}) must be <= end ({end})");
        Self { start, end }
    }

    /// Constructs a new zero-width [`Span`] at `offset`.
    pub(crate) fn at(offset: usize) -> Self {
        Self { start: offset, end: offset }
    }

    /// Returns the start of this span, measured as a byte offset.
    #[inline]
    pub fn start(&self) -> usize {
        self.start
    }

    /// Returns the end of this span, measured as a byte offset.
    #[inline]
    pub fn end(&self) -> usize {
        self.end
    }
}

impl Display for Span {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}
