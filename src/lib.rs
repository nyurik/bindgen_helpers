#![allow(clippy::needless_doctest_main)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = include_str!("../README.md")]

pub use bindgen::*;
pub use convert_case::Case;
pub use regex::Regex;

mod renamer;
pub use renamer::*;

mod define_enum;
pub use define_enum::*;

mod enum_style;
pub use enum_style::{EnumOptions, EnumStyle, NameClashError};

mod helpers;
pub use helpers::*;

#[cfg(feature = "config")]
mod config;
#[cfg(feature = "config")]
pub use config::*;

/// Rename a C enum and its values, and generate it as a Rust `enum` (bindgen's `rustified_enum`).
///
/// Use it only for an enum whose values Rust sends to C and never gets back: a value the header does not list, in
/// a Rust `enum`, is undefined behavior. For values that come back from C, use [`newtype_enum!`]; for flags,
/// [`bitfield_enum!`].
///
/// Options, in this order, all optional: `derive: [..]` (extra derives, such as `strum::IntoStaticStr`), any
/// number of `remove:` regexes, `case:` (a [`Case`] variant, or `none` to keep the names as they are; the default
/// is `Pascal`), then explicit `"C" => "Rust"` renames.
///
/// ```
/// use bindgen_helpers::{rustified_enum, BindingsBuilder, Builder};
///
/// let mut helpers = BindingsBuilder::new(Builder::default(), false);
/// // `COLOR_DARK_GREEN` is `Color::DarkGreen`, and strum gives each variant its name
/// rustified_enum!(helpers, "color_e" => "Color", derive: [strum::IntoStaticStr], remove: "^COLOR_");
/// ```
#[macro_export]
macro_rules! rustified_enum {
    (
        $cb:expr,
        $c_name:literal => $rust_name:literal
        $(, derive: [$($derive:path),* $(,)?])?
        $(, remove: $remove:literal)*
        $(, case: $case:ident)?
        $(, $itm:literal => $ren:literal)*
        $(,)?
    ) => {
        $crate::__rename_enum!(
            Rust, false, $cb, $c_name => $rust_name;
            names: []; derive: [$($($derive),*)?]; remove: [$($remove),*]; case: [$($case)?];
            renames: [$($itm => $ren),*]
        )
    };
}

/// The 0.6 name of [`rustified_enum!`], with the same options: it generates a Rust `enum`.
///
/// Deprecated because the name does not say so: for an enum whose values come back from C, a Rust `enum` is
/// undefined behavior when C returns a value the header does not list. Use [`rustified_enum!`] for values only
/// ever passed to C, [`newtype_enum!`] for values that come back from C, and [`bitfield_enum!`] for flags.
#[deprecated(
    since = "0.8.0",
    note = "use `rustified_enum!` for a Rust enum, or `newtype_enum!` if the values come back from C"
)]
#[macro_export]
macro_rules! rename_enum {
    ($($args:tt)*) => {
        $crate::rustified_enum!($($args)*)
    };
}

/// Rename a C enum and its values, and generate it as a newtype: a `#[repr(transparent)]` struct over the C
/// integer, with an associated constant per value (bindgen's `newtype_enum`). Every value is valid, also one the
/// header does not list, so it is the right choice for values that come back from C: status codes, event ids.
///
/// It also gets a generated `ALL`, `name()` and a `Debug` that prints the constant's name (see
/// [`EnumOptions::names`]); `names: false` keeps bindgen's derived `Debug` instead.
///
/// Options, in this order, all optional: `names: false`, `derive: [..]`, any number of `remove:` regexes, `case:`
/// (a [`Case`] variant, or `none`; the default keeps the case of the C names, as Rust constants are upper case),
/// then explicit `"C" => "Rust"` renames.
///
/// ```
/// use bindgen_helpers::{newtype_enum, BindingsBuilder, Builder};
///
/// let mut helpers = BindingsBuilder::new(Builder::default(), false);
/// // `STATUS_BAD_PARAM` is `Status::BAD_PARAM`, and `format!("{:?}", Status(2))` is `BAD_PARAM`
/// newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_");
/// // Pascal-case constants instead: `MODE_AUTO` is `Mode::Auto`
/// newtype_enum!(helpers, "mode_e" => "Mode", remove: "^MODE_", case: Pascal);
/// ```
#[macro_export]
macro_rules! newtype_enum {
    (
        $cb:expr,
        $c_name:literal => $rust_name:literal
        $(, names: $names:literal)?
        $(, derive: [$($derive:path),* $(,)?])?
        $(, remove: $remove:literal)*
        $(, case: $case:ident)?
        $(, $itm:literal => $ren:literal)*
        $(,)?
    ) => {
        $crate::__rename_enum!(
            Newtype, true, $cb, $c_name => $rust_name;
            names: [$($names)?]; derive: [$($($derive),*)?]; remove: [$($remove),*]; case: [$($case)?];
            renames: [$($itm => $ren),*]
        )
    };
}

/// Rename a C enum of flags and its values, and generate it as a newtype with the bit operators (bindgen's
/// `bitfield_enum`): `OpenFlags::READ | OpenFlags::WRITE`. Every value is valid.
///
/// Options, in this order, all optional: `names: true` (a generated `ALL`, `name()` and a `Debug` that prints the
/// name of a single flag, see [`EnumOptions::names`]; a combination prints as a number), `derive: [..]`, any number
/// of `remove:` regexes, `case:` (as in [`newtype_enum!`]), then explicit `"C" => "Rust"` renames.
///
/// ```
/// use bindgen_helpers::{bitfield_enum, BindingsBuilder, Builder};
///
/// let mut helpers = BindingsBuilder::new(Builder::default(), false);
/// // `OPEN_READ` is `OpenFlags::READ`
/// bitfield_enum!(helpers, "open_flags" => "OpenFlags", remove: "^OPEN_");
/// ```
#[macro_export]
macro_rules! bitfield_enum {
    (
        $cb:expr,
        $c_name:literal => $rust_name:literal
        $(, names: $names:literal)?
        $(, derive: [$($derive:path),* $(,)?])?
        $(, remove: $remove:literal)*
        $(, case: $case:ident)?
        $(, $itm:literal => $ren:literal)*
        $(,)?
    ) => {
        $crate::__rename_enum!(
            Bitfield, false, $cb, $c_name => $rust_name;
            names: [$($names)?]; derive: [$($($derive),*)?]; remove: [$($remove),*]; case: [$($case)?];
            renames: [$($itm => $ren),*]
        )
    };
}

/// What [`rustified_enum!`], [`newtype_enum!`] and [`bitfield_enum!`] expand to: a call of `rename_enum` with the
/// style and the default of `names` of the macro.
#[doc(hidden)]
#[macro_export]
macro_rules! __rename_enum {
    (
        $style:ident, $default_names:literal, $cb:expr, $c_name:literal => $rust_name:literal;
        names: [$($names:literal)?]; derive: [$($derive:path),*]; remove: [$($remove:literal),*];
        case: [$($case:ident)?]; renames: [$($itm:literal => $ren:literal),*]
    ) => {
        #[allow(clippy::needless_update)]
        $cb.rename_enum(
            $c_name,
            $rust_name,
            $crate::IdentRenamer {
                remove: {
                    let patterns: Vec<&str> = vec![$($remove),*];
                    if patterns.is_empty() {
                        None
                    } else {
                        Some(
                            patterns
                                .into_iter()
                                .map(|v| $crate::Regex::new(v).expect("Unable to compile regex for remove parameter"))
                                .collect()
                        )
                    }
                },
                case: $crate::__enum_case!($style; $($case)?),
                renames: vec![$( ($itm.into(), $ren.into()), )*].into_iter().collect(),
                ..$crate::IdentRenamer::default()
            },
            $crate::EnumOptions::new($crate::EnumStyle::$style)
                .names($crate::__last!($default_names $(, $names)?))
                .derive({
                    let derives: Vec<String> = vec![$(stringify!($derive).replace(" :: ", "::")),*];
                    derives
                }),
        );
    };
}

/// `case: none` keeps names as they are; any other name is a [`Case`] variant.
#[doc(hidden)]
#[macro_export]
macro_rules! __case {
    (none) => {
        None
    };
    ($case:ident) => {
        Some($crate::Case::$case)
    };
}

/// The case of an enum macro's values: the `case:` option, else the style's default (see
/// [`EnumStyle::default_case`]).
#[doc(hidden)]
#[macro_export]
macro_rules! __enum_case {
    ($style:ident; $case:ident) => {
        $crate::__case!($case)
    };
    ($style:ident;) => {
        $crate::EnumStyle::$style.default_case()
    };
}

/// The last of one or two values: an option, if given, after its default.
#[doc(hidden)]
#[macro_export]
macro_rules! __last {
    ($default:literal) => {
        $default
    };
    ($default:literal, $value:literal) => {
        $value
    };
}

/// Macro to collect matching integer `#define` constants into a Rust enum.
#[macro_export]
macro_rules! define_enum {
    (
        $cb:expr,
        $rust_name:ident,
        $c_name:literal
        $(, repr = $repr:ident)?
        $(, min: $min:literal)?
        $(, max: $max:literal)?
        $(, exclude: $exclude:literal)*
        $(, sort: $sort:ident)?
        $(, derive: [$($derive:path),* $(,)?])?
        $(, remove: $remove:literal)*
        $(, case: $case:ident)?
        $(, $itm:literal => $ren:literal)*
        $(,)?
    ) => {
        #[allow(clippy::needless_update)]
        let define_enum = $crate::DefineEnum::new(
            stringify!($rust_name),
            $crate::Regex::new($c_name).expect("Unable to compile regex for define enum"),
            $crate::IdentRenamer {
                remove: {
                    let patterns: Vec<&str> = vec![$($remove),*];
                    if patterns.is_empty() {
                        None
                    } else {
                        Some(
                            patterns
                                .into_iter()
                                .map(|v| $crate::Regex::new(v).expect("Unable to compile regex for remove parameter"))
                                .collect()
                        )
                    }
                },
                $( case: $crate::__case!($case), )?
                renames: vec![$( ($itm.into(), $ren.into()), )*].into_iter().collect(),
                ..$crate::IdentRenamer::default_case($crate::Case::Pascal)
            },
        );
        $( let define_enum = define_enum.with_repr(stringify!($repr)); )?
        $( let define_enum = define_enum.sort($crate::DefineEnumSort::$sort); )?
        $(
            let define_enum = define_enum.derives(
                vec![$( stringify!($derive).replace(" :: ", "::"), )*]
            );
        )?
        $( let define_enum = define_enum.min($min); )?
        $( let define_enum = define_enum.max($max); )?
        $(
            let define_enum = define_enum.exclude(
                $crate::Regex::new($exclude).expect("Unable to compile regex for exclude parameter")
            );
        )*
        $cb.define_enum(define_enum);
    };
}
