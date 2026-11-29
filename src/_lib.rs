#![doc = "[`type_level_enum!`]: `type_level_enum!`"]
#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![allow(unused_braces)]

extern crate self as type_level_enum;

/// The whole point of the crate. Defines a type-level-lifted `enum` definition.
///
/// See the [crate-level docs][`crate`] for more info.
///
/// ## Syntax
///
/// ```rust
/// use ::type_level_enum::type_level_enum;
///
/// type_level_enum! {
///     /// Optional docs…
///     pub // Optional privacy
///     enum BaseName : KindName {
///         OneVariantName,
///         /// Variants can have docs too.
///         AnotherVariantName,
///         // …
///     }
/// }
/// ```
///
///   - produces `BaseName::OneVariantName` and `BaseName::AnotherVariantName` being valid types
///     which both implement `BaseName::KindName`.
///
///     This is the root of the "type-level `enum`"
///
///       - Notably, it allows using `<E: BaseName::KindName>` genericity, which each of the
///         variants (and those variants only! As the trait is _sealed_) shall be able to use.
///
/// See, for instance, [`crate::example`] for the archetypical type-level `bool` example.
///
/// ## Reïfication / value-realm `match`ing
///
/// For convenience, this macro also embeds a "reïfication" operator, _i.e._, something that helps
/// value-realm code / `fn` bodies operate on _values_[^const_block]:
///
/// [^const_block]: ideally done in a `const {}`-block.
///
///   1. Given `<E: BaseName::KindName>`, it will have an `E::VALUE` associated `const` **_value_**.
///
///   1. This value shall be of the type `BaseName::ValueEnum`, a "good ol'" _value_ `enum` type,
///      with eponymous variants.
///
/// Thereby allowing the following code:
///
/// ```rust
/// use ::type_level_enum::type_level_enum;
///
/// type_level_enum! {
///     /// Optional docs…
///     pub // Optional privacy
///     enum BaseName : KindName {
///         OneVariantName,
///         AnotherVariantName,
///         // …
///     }
/// }
///
/// fn example<E: BaseName::KindName>() -> i32 {
///     const {
///         match E::VALUE {
///             BaseName::ValueEnum::OneVariantName => 42,
///             BaseName::ValueEnum::AnotherVariantName => 27,
///         }
///     }
/// }
/// ```
///
/// ## Optional extra Implied/Entailed/`super` `trait`s/bounds
///
/// In some more advanced cases, you might want to attach extra, specific, `trait` functionality
/// to each of these variants (this is initially to be done _separately_ to this macro usage, though
/// explicit `impl`s).
///
/// However, if you just write those `impl`s by hand, even if you're technically "exhaustive" with
/// your `impl`s insofar you've written one for each and every one _concrete_ variant of the
/// type-level `enum`, Rust will not consider that to be "exhaustive enough", sort to speak:
/// given a general `<E: BaseName::KindName>`, you will _not_ have it entailing `E : YourTrait`
/// out of the box.
///
/// In order to achieve that, you'd have to write a blanket/_generic_-over
/// `BaseName::KindName` `impl` (and, _e.g._, use the aforementioned reïfication and `match` block
/// to have special logic for each).
///
/// Or, you can use this extra feature/functionality from the macro:
///
/// ### You can provide an optional[^1] `: YourTrait` bound after the `KindName`!
///
/// [^1]: though _single_, _i.e._, at most one. Feel free to define a "`trait_alias!`" of some sorts
/// should you wish to provide multiple such entailed/super `trait`s.
///
/// ```rust
/// # fn main() {}
/// use ::type_level_enum::type_level_enum;
///
/// trait Duck {
///     fn quack();
/// }
///
/// type_level_enum! {
///     enum Animal : Kind : Duck {
///         RubberDuck,
///         QuackingDog,
///     }
/// }
/// // This now requires that the following two impls be provided:
/// impl Duck for Animal::RubberDuck {
///     fn quack() {
///         println!("**Deflating noises**");
///     }
/// }
/// impl Duck for Animal::QuackingDog {
///     fn quack() {
///         println!("\
///             Wouf! — barked the dog, pleading for bread. \
///             It then spread its wings, and flew away!??
///         ");
///     }
/// }
///
/// fn demo<A: Animal::Kind>() {
///     A::quack(); // OK!
/// }
/// ```
#[macro_export]
macro_rules! type_level_enum {(
    $($(#[doc $($doc:tt)*])+)?
    $pub:vis
    enum $EnumName:ident : $Kind:ident $(: $Super:path)? {
        $(
            $(#[doc = $variant_doc:expr])*
            $VariantName:ident
        ),+ $(,)?
    }
) => (
    $(
        $(#[doc $($doc)*])+
        ///
    )?
    #[doc = concat!(
        "Type-level <code>enum { "
        $(, stringify!($VariantName), )", "+
        " }</code>."
    )]
    ///
    /// ```rust
    /// # use stringify as type_level_enum; _ =
    /// type_level_enum! {
    #[doc = concat!(
        "    ", stringify!($pub), "enum ", stringify!($EnumName), " : ", stringify!($Kind), " {",
    )]
    $(
        $(
            #[doc = concat!("        ///", $variant_doc)]
        )*
        #[doc = concat!("        ", stringify!($VariantName), ", ")]
    )+
    ///     }
    /// }
    /// ```
    #[allow(warnings, clippy::all)]
    $pub
    mod $EnumName {
        #[allow(unused)]
        use super::*;

        #[doc = concat!(
            "Express ",
            "<code>: [", stringify!($EnumName), "][super::", stringify!($EnumName), "]</code>",
            " at the type-level (_i.e._, a trait bound).",
        )]
        pub
        trait $Kind : seal::Sealed {
            const VALUE: ValueEnum;
        }

        pub
        enum ValueEnum {
            $(
                $(#[doc = $variant_doc])*
                $VariantName,
            )+
        }

        mod seal {
            #[allow(unused)]
            use super::super::*;

            pub
            trait Sealed
            :
                $($Super +)?
                'static + ::core::marker::Send + ::core::marker::Sync + ::core::marker::Unpin
                + ::core::marker::Sized // notably to opt out of `dyn`.
            {}
        }

        $(
            $(#[doc = $variant_doc])*
            pub
            enum $VariantName {}

            impl seal::Sealed for $VariantName {}

            impl $Kind for $VariantName {
                const VALUE: ValueEnum = ValueEnum::$VariantName;
            }
        )+
    }
)}

#[doc(no_inline)]
pub use example::Bool;

pub
mod example;

/// Convenience utility, which can be used to constrain a [`type_level_enum!`]-generic type
/// parameter to be of a specific variant:
///
/// ```rust
/// use ::type_level_enum::{Bool, Is};
///
/// fn only_with_true<B: Bool::T>()
/// where
///     // Constrain `B` to be `Bool::True`.
///     Bool::True : Is<ItSelf = B>,
///     // Recommended in this specific order to help type-inference, as it flows left-to-right.
/// {
///     // …
/// }
/// ```
///
/// This can be handy when having such a [`type_level_enum!`]-generic type parameter over a whole
/// `impl`, and prefering to provide all the methods in a single `impl` block/swoop, with the
/// specific-variant-constrained methods constrained this way, rather than using separate `impl`
/// blocks. This can subjectively improve the shape/curability of the generated documents, and will
/// relatedly improve the quality of the diagnostics:
///
/// ```rust
/// use ::type_level_enum::{Is, type_level_enum};
///
/// type_level_enum! {
///     pub
///     enum Frobnicability : T {
///         CanFrobnicate,
///         NoFrobnication,
///     }
/// }
///
/// pub
/// struct GenericTy<F: Frobnicability::T> {
///     // …
///     _p: ::core::marker::PhantomData<fn() -> F>,
/// }
///
/// impl<F: Frobnicability::T> GenericTy<F> {
///     pub
///     fn new(/* … */) -> Self {
///         Self {
///             // …
///             _p: ::core::marker::PhantomData,
///         }
///     }
///
///     pub
///     fn frobnicate(&mut self)
///     where
///         Frobnicability::CanFrobnicate : Is<ItSelf = F>,
///     {
///         // …
///     }
/// }
///
/// let mut f = GenericTy::<Frobnicability::CanFrobnicate>::new();
/// f.frobnicate(); // OK
///
/// #[cfg(any())] { // would error
///     let mut f = GenericTy::<Frobnicability::NoFrobnication>::new();
///     f.frobnicate(); // Error!
/// }
/// ```
///
/// For instance, this approach produces the following diagnostic/error message,
/// should the `would error` snippet be activated:
///
/// ```rust ,compile_fail
/// # () = 42; /*
/// error[E0271]: type mismatch resolving `<CanFrobnicate as Is>::ItSelf == NoFrobnication`
///   --> src/_lib.rs:163:7
///    |
/// 44 |     f.frobnicate(); // Error!
///    |       ^^^^^^^^^^ expected `NoFrobnication`, found `CanFrobnicate`
///    |
/// note: required by a bound in `GenericTy::<F>::frobnicate`
///   --> src/_lib.rs:152:44
///    |
/// 31 |     fn frobnicate(&mut self)
///    |        ---------- required by a bound in this associated function
/// 32 |     where
/// 33 |         Frobnicability::CanFrobnicate : Is<ItSelf = F>,
///    |                                            ^^^^^^^^^^ required by this bound in `GenericTy::<F>::frobnicate`
/// # */
/// ```
///
/// Compare this to what an `impl GenericTy<Frobnicability::CanFrobnicate>`-gated method would have
/// produced:
///
/// ```rust ,compile_fail
/// # () = 42; /*
/// error[E0599]: no method named `frobnicate` found for struct `GenericTy<NoFrobnication>` in the current scope
///   --> src/_lib.rs:163:7
///    |
/// 15 | / pub
/// 16 | | struct GenericTy<F: Frobnicability::T> {
///    | |______________________________________- method `frobnicate` not found for this struct
/// ...
/// 44 |       f.frobnicate(); // Error!
///    |         ^^^^^^^^^^ method not found in `GenericTy<NoFrobnication>`
///    |
///    = note: the method was found for
///            - `GenericTy<CanFrobnicate>`
/// # */
/// ```
pub
trait Is {
    type ItSelf : ?Sized;
}

impl<T : ?Sized> Is for T {
    type ItSelf = Self;
}
