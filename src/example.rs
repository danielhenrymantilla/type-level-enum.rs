//! Example usage of the macro, to produce a type-level `bool`.
//!
//! Should you, for any reason[^reason], prefer using this over an actual `const`-generic `bool`, you are
//! free to do so, hence the top-of-crate reëxport thereof.
//!
//! For reference, here is the code of this module:
//!
//! ```rust
#![doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/", file!()))]
//! ```
//!
//! [^reason]: we can't write `where T : Trait<ASSOC = true>`, so replacing
//! `const ASSOC: bool` with `#[allow(nonstandard_style)] type ASSOC: Bool::T;` can come in handy
//! in this regard, allowing `where T : Trait<ASSOC = Bool::True>`.

use ::type_level_enum::type_level_enum;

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
