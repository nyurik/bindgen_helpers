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

/// Macro to help define renaming rules for an enum and its values, and how the enum is generated.
/// See an example in the [`BindingsBuilder`] documentation.
///
/// Options, in this order, all optional: `style:` (`rust`, the default, `newtype` or `bitfield`, see
/// [`EnumStyle`]), `names: true` (see [`EnumOptions::names`]), `derive: [..]`, any number of `remove:` regexes,
/// `case:` (a [`Case`] variant, or `none` to keep the names as they are), then explicit `"C" => "Rust"` renames.
///
/// ```
/// use bindgen_helpers::{rename_enum, BindingsBuilder, Builder};
///
/// let mut helpers = BindingsBuilder::new(Builder::default(), false);
/// // `status_e` values come back from C: a newtype keeps unlisted ones valid. `STATUS_BAD_PARAM` is `BadParam`.
/// rename_enum!(helpers, "status_e" => "Status", style: newtype, names: true, remove: "^STATUS_");
/// // A Rust enum, with names from strum instead
/// rename_enum!(helpers, "color_e" => "Color", derive: [strum::IntoStaticStr], remove: "^COLOR_");
/// // Keep the values as they are: `MODE_AUTO` stays `MODE_AUTO`
/// rename_enum!(helpers, "mode_e" => "Mode", style: newtype, case: none);
/// ```
#[macro_export]
macro_rules! rename_enum {
    (
        $cb:expr,
        $c_name:literal => $rust_name:literal
        $(, style: $style:ident)?
        $(, names: $names:literal)?
        $(, derive: [$($derive:path),* $(,)?])?
        $(, remove: $remove:literal)*
        $(, case: $case:ident)?
        $(, $itm:literal => $ren:literal)*
        $(,)?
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
                $( case: $crate::__case!($case), )?
                renames: vec![$( ($itm.into(), $ren.into()), )*].into_iter().collect(),
                ..$crate::IdentRenamer::default_case($crate::Case::Pascal)
            },
            $crate::EnumOptions::new($crate::__style!($($style)?))
                $( .names($names) )?
                $( .derive([$(stringify!($derive).replace(" :: ", "::")),*]) )?,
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

/// The [`EnumStyle`] of a `style:` option.
#[doc(hidden)]
#[macro_export]
macro_rules! __style {
    () => {
        $crate::EnumStyle::Rust
    };
    (rust) => {
        $crate::EnumStyle::Rust
    };
    (newtype) => {
        $crate::EnumStyle::Newtype
    };
    (bitfield) => {
        $crate::EnumStyle::Bitfield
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
