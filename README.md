# onion

A minimal data format for data storage and config.

## Features
- zero-copy parsing
- `no_std` compatible
- derive macros for conversion
- `onion!` macro for compile-time parsing

## Syntax
```txt
{
    foo: "bar",
    baz: 3.14,
    qux: [null, 13, true, 'a'],
}
```

## Usage
```rust
use onion::{Onion, onion, IntoOnion, FromOnion, parse};

#[derive(IntoOnion, FromOnion)]
struct Point {
    x: i64,
    y: i64,
}

// borrow from the source string
#[derive(IntoOnion, FromOnion)]
#[onion(borrow('src))]
struct Foo<'src> {
    s: &'src str,
}

fn main() {
    // round-trip conversion
    let o: Onion = Point { x: 1, y: 2 }.into();
    let point: Point = o.try_into().unwrap();
    
    // parses at runtime
    let o: Onion = parse("{ x: 1, y: 2 }").unwrap();
    
    // parses at compile-time
    let o: Onion = onion! {
        {
            x: 1,
            y: 2,
        }
    };
}
```

## Feature Flags
- `parser` - enables the zero-copy parser for `&str` into `Onion`
- `macros` - enables the `onion!`, `IntoOnion`, and `FromOnion` macros
- `alloc` - enables the `alloc` crate with additional features across all crates
