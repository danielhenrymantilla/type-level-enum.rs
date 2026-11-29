# `::type-level-enum`

DIY `const`-generic `enum`s, sort to speak: define `enum`s which the macro lifts to the type-generic realm!

[![Repository](https://img.shields.io/badge/repository-GitHub-brightgreen.svg)](
https://github.com/danielhenrymantilla/type-level-enum.rs)
[![Latest version](https://img.shields.io/crates/v/type-level-enum.svg)](
https://crates.io/crates/type-level-enum)
[![Documentation](https://docs.rs/type-level-enum/badge.svg)](
https://docs.rs/type-level-enum)
[![MSRV](https://img.shields.io/badge/MSRV-1.79.0-white)](
https://gist.github.com/danielhenrymantilla/9b59de4db8e5f2467ed008b3c450527b)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)](
https://github.com/rust-secure-code/safety-dance/)
[![License](https://img.shields.io/crates/l/type-level-enum.svg)](
https://github.com/danielhenrymantilla/type-level-enum.rs/blob/master/LICENSE-ZLIB)
[![CI](https://github.com/danielhenrymantilla/type-level-enum.rs/workflows/CI/badge.svg)](
https://github.com/danielhenrymantilla/type-level-enum.rs/actions)
[![no_std compatible](https://img.shields.io/badge/no__std-compatible-success.svg)](
https://github.com/rust-secure-code/safety-dance/)

<!-- Templated by `cargo-generate` using https://github.com/danielhenrymantilla/proc-macro-template -->

See [`type_level_enum!`], the main point of the crate, for more info about this.

## Example

```rust
use ::type_level_enum::type_level_enum;

type_level_enum! {
    /// Type-level `bool`.
    ///
    /// Ought mostly to be used with concrete [`Bool::True`] and [`Bool::False`] types, though
    /// in generic contexts <code>\<B: [Bool::T]\></code> can be used. The body, if desired, can
    /// branch on this using [`B::VALUE`][`Bool::T::VALUE`], and match against:
    ///   - either [`Bool::ValueEnum::True`],
    ///   - or [`Bool::ValueEnum::False`]
    pub enum Bool : T {
        /// Type-level `true`
        True,
        /// Type-level `false`
        False,
    }
}

pub
const
fn as_runtime_bool<B: Bool::T>() -> bool {
    const {
        match B::VALUE {
            Bool::ValueEnum::True => true,
            Bool::ValueEnum::False => false,
        }
    }
}
```

[`type_level_enum!`]: https://docs.rs/type-level-enum/*/type_level_enum/macro.type_level_enum.html
