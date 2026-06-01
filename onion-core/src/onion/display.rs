use super::Onion::{self, *};
use core::fmt::{Display, Formatter, Result, Write};

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;

impl Display for Onion<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Renderer::new(f).render(self)
    }
}

/// Represents a type that can be rendered into a [`Renderer`].
trait Render {
    /// Renders `self` into `r`.
    fn render(&self, r: &mut Renderer) -> Result;
}

/// Wraps a [`Formatter`] with indentation state for rendering.
struct Renderer<'a, 'b> {
    f: &'a mut Formatter<'b>,
    #[cfg(feature = "alloc")]
    indent: usize,
}

impl<'a, 'b> Renderer<'a, 'b> {
    /// Constructs a new [`Renderer`] wrapping `f`.
    fn new(f: &'a mut Formatter<'b>) -> Self {
        Self { f, #[cfg(feature = "alloc")] indent: 0 }
    }

    /// Renders `value` into `self`.
    fn render(&mut self, value: &impl Render) -> Result {
        value.render(self)
    }

    /// Writes indentation whitespaces for the current level.
    #[cfg(feature = "alloc")]
    fn indent(&mut self) -> Result {
        for _ in 0..self.indent {
            write!(self , "    ")?;
        }

        Ok(())
    }

    /// Writes indentation, then calls `f`.
    #[cfg(feature = "alloc")]
    fn indented(&mut self, f: impl FnOnce(&mut Self) -> Result) -> Result {
        self.indent()?;
        f(self)
    }

    /// Calls `f` with the indentation level incremented by one.
    #[cfg(feature = "alloc")]
    fn with_indent<F, R>(&mut self, f: F) -> R
    where
        F: FnOnce(&mut Self) -> R,
    {
        self.indent += 1;
        let value = f(self);
        self.indent -= 1;
        value
    }
}

impl Write for Renderer<'_, '_> {
    fn write_str(&mut self, s: &str) -> Result {
        write!(self.f, "{s}")
    }
}

impl Render for Onion<'_> {
    fn render(&self, r: &mut Renderer) -> Result {
        match self {
            Null => r.render(&()),
            Int(v) => r.render(v),
            Float(v) => r.render(v),
            Bool(v) => r.render(v),
            Char(v) => r.render(v),

            Str(v) => r.render(v),

            #[cfg(feature = "alloc")]
            List(v) => r.render(v),
            #[cfg(feature = "alloc")]
            Map(v) => r.render(v),
        }
    }
}

impl Render for () {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "null")
    }
}

impl Render for i64 {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "{self}")
    }
}

impl Render for f64 {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "{self}")
    }
}

impl Render for bool {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "{self}")
    }
}

impl Render for char {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "'{self}'")
    }
}

#[cfg(feature = "alloc")]
impl Render for Cow<'_, str> {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "\"{self}\"")
    }
}

#[cfg(not(feature = "alloc"))]
impl Render for &str {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "\"{self}\"")
    }
}

#[cfg(feature = "alloc")]
impl Render for Vec<Onion<'_>> {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "[")?;

        let mut iter = self.iter();
        if let Some(first) = iter.next() {
            r.render(first)?;

            for item in iter {
                write!(r, ", ")?;
                r.render(item)?;
            }
        }

        write!(r, "]")
    }
}

#[cfg(feature = "alloc")]
impl Render for BTreeMap<Cow<'_, str>, Onion<'_>> {
    fn render(&self, r: &mut Renderer) -> Result {
        write!(r, "{{")?;

        if self.is_empty() {
            write!(r, "}}")?;
            return Ok(());
        }

        writeln!(r)?;

        r.with_indent(|r| {
            for (k, v) in self {
                r.indented(|r| {
                    write!(r, "{k}: ")?;
                    r.render(v)
                })?;

                writeln!(r, ",")?;
            }

            Ok(())
        })?;

        r.indented(|r| write!(r, "}}"))
    }
}
