use std::fmt::Write as _;

use bindgen::callbacks::EnumVariantValue;
use convert_case::Case;

/// How bindgen generates a C enum renamed with [`rename_enum`](crate::BindingsBuilder::rename_enum).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum EnumStyle {
    /// A Rust `enum` (bindgen's `rustified_enum`). Only for enums whose values never come from C, or come only from
    /// a C library that never returns a value the header does not list: any other value is undefined behavior.
    #[default]
    Rust,
    /// A `#[repr(transparent)]` struct over the C integer, with an associated constant per value (bindgen's
    /// `newtype_enum`). Every value is valid, also those the header does not list.
    Newtype,
    /// Like [`Newtype`](Self::Newtype), plus the bit operators (bindgen's `bitfield_enum`), for flags.
    Bitfield,
}

/// How [`rename_enum`](crate::BindingsBuilder::rename_enum) generates a C enum: its [`EnumStyle`], whether it gets a
/// generated `name()`, `ALL` and `Debug` ([`names`](Self::names)), and any extra derives.
///
/// ```
/// use bindgen_helpers::{EnumOptions, EnumStyle};
///
/// let options = EnumOptions::new(EnumStyle::Newtype)
///     .names(true)
///     .derive(["serde::Serialize"]);
/// ```
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct EnumOptions {
    /// How bindgen generates the enum.
    pub style: EnumStyle,
    /// Generate `name()`, `ALL` and a `Debug` that prints the constant's name, in place of bindgen's derived `Debug`
    /// (types that contain the enum keep deriving theirs). Newtype and bitfield enums only: a Rust enum derives
    /// `Debug`, and can derive names too (`strum::IntoStaticStr` with [`derive`](Self::derive)). A bitfield value
    /// with several flags set has no name: it prints as a number, `Flags(3)`.
    pub names: bool,
    /// Extra derives, e.g. `strum::IntoStaticStr` or `serde::Serialize`, added after bindgen's own.
    pub derives: Vec<String>,
}

impl EnumStyle {
    /// The case of the values when a rule sets none: `Pascal` for the variants of a Rust enum (`BadParam`), and
    /// none for the associated constants of a newtype or bitfield enum, which keep the case of the C name
    /// (`BAD_PARAM`), as Rust constants do.
    #[must_use]
    pub const fn default_case(self) -> Option<Case<'static>> {
        match self {
            Self::Rust => Some(Case::Pascal),
            Self::Newtype | Self::Bitfield => None,
        }
    }
}

impl EnumOptions {
    /// Options with the given style, no names and no extra derives.
    #[must_use]
    pub fn new(style: EnumStyle) -> Self {
        Self {
            style,
            ..Self::default()
        }
    }

    /// Generate `name()`, `ALL` and `Debug` (newtype and bitfield enums only).
    #[must_use]
    pub fn names(mut self, names: bool) -> Self {
        self.names = names;
        self
    }

    /// Add derives, e.g. `["strum::IntoStaticStr"]`.
    #[must_use]
    pub fn derive<S: Into<String>>(
        mut self,
        derives: impl IntoIterator<Item = S>,
    ) -> Self {
        self.derives.extend(derives.into_iter().map(Into::into));
        self
    }

    /// # Panics
    /// If [`names`](Self::names) is set for a [`EnumStyle::Rust`] enum.
    pub(crate) fn validate(&self, c_name: &str) {
        assert!(
            !(self.names && self.style == EnumStyle::Rust),
            "enum `{c_name}`: `names` needs the newtype or bitfield style; a Rust enum derives `Debug` \
             (use `derive` with `strum::IntoStaticStr` for names)"
        );
    }
}

/// An enum with [`EnumOptions::names`]: its Rust name, and its values as the parse reported them.
#[derive(Debug, Clone)]
pub(crate) struct NamedEnum {
    pub(crate) rust_name: String,
    /// (Rust constant name, value), in header order.
    pub(crate) values: Vec<(String, i128)>,
}

pub(crate) fn variant_value(value: EnumVariantValue) -> i128 {
    match value {
        EnumVariantValue::Boolean(v) => i128::from(v),
        EnumVariantValue::Signed(v) => i128::from(v),
        EnumVariantValue::Unsigned(v) => i128::from(v),
    }
}

/// The items [`NamedEnum::render`] adds to an enum: a constant of the same name would clash.
const GENERATED_ITEMS: [&str; 2] = ["ALL", "name"];

/// A constant of an enum with [`EnumOptions::names`] has the name of a generated item, `ALL` or `name`.
#[derive(Debug, thiserror::Error)]
#[error("enum `{rust_name}`: its constant `{name}` clashes with the generated `{name}`; rename it (`renames`)")]
pub struct NameClashError {
    /// The Rust name of the enum.
    pub rust_name: String,
    /// The constant's name.
    pub name: String,
}

impl NamedEnum {
    /// A constant named like a generated item.
    pub(crate) fn clash(&self) -> Option<NameClashError> {
        self.values
            .iter()
            .find(|(name, _)| GENERATED_ITEMS.contains(&name.as_str()))
            .map(|(name, _)| NameClashError {
                rust_name: self.rust_name.clone(),
                name: name.clone(),
            })
    }

    /// `ALL`, `name()` and `Debug` of a newtype enum. `ALL` lists the values, not the constants, whose names bindgen
    /// may have changed (`loop` is `loop_`). `name()` returns the first constant of each value, so an alias adds no
    /// unreachable match arm.
    pub(crate) fn render(&self) -> String {
        let Self { rust_name, values } = self;
        let mut out = String::new();
        let _ = writeln!(out, "\nimpl {rust_name} {{");
        out.push_str("    /// Every value of the C enum, in header order (aliases included).\n");
        let _ = write!(out, "    pub const ALL: &'static [Self] = &[");
        for (i, (_, value)) in values.iter().enumerate() {
            let sep = if i == 0 { "" } else { ", " };
            let _ = write!(out, "{sep}Self({value})");
        }
        out.push_str("];\n\n");
        out.push_str(
            "    /// The name of the constant with this value, or `None` for a value the C header does not list.\n",
        );
        out.push_str("    #[must_use]\n");
        out.push_str("    pub const fn name(self) -> Option<&'static str> {\n");
        out.push_str("        match self.0 {\n");
        let mut seen = Vec::new();
        for (name, value) in values {
            if !seen.contains(value) {
                seen.push(*value);
                let _ =
                    writeln!(out, "            {value} => Some(\"{name}\"),");
            }
        }
        out.push_str("            _ => None,\n        }\n    }\n}\n\n");
        let _ = writeln!(out, "impl ::core::fmt::Debug for {rust_name} {{");
        out.push_str(
            "    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {\n",
        );
        out.push_str("        match self.name() {\n");
        out.push_str("            Some(name) => f.write_str(name),\n");
        let _ = writeln!(
            out,
            "            None => f.debug_tuple(\"{rust_name}\").field(&self.0).finish(),"
        );
        out.push_str("        }\n    }\n}\n");
        out
    }
}

/// Remove `Debug` from the derives of `pub struct {rust_name}(` in `bindings`, so that the generated `Debug` can
/// replace it. bindgen's own `no_debug` would also take `Debug` away from every type that contains the enum. Returns
/// whether the struct is in `bindings` (an allowlist may have left it out).
pub(crate) fn strip_derived_debug(
    bindings: &mut String,
    rust_name: &str,
) -> bool {
    let decl = format!("pub struct {rust_name}(");
    let Some(at) = bindings
        .match_indices(&decl)
        .map(|(i, _)| i)
        .find(|&i| i == 0 || bindings[..i].ends_with('\n'))
    else {
        return false;
    };
    // The struct's own derive, `#[derive(..)]`: only attributes (`#[repr(transparent)]`) between its `)]` and the
    // struct, not another item.
    let Some((derive, list_end)) =
        bindings[..at].rfind("#[derive(").and_then(|d| {
            let list_end = d + bindings[d..at].find(")]")?;
            bindings[list_end + 2..at]
                .lines()
                .all(|line| {
                    line.trim().is_empty()
                        || line.trim_start().starts_with("#[")
                })
                .then_some((d, list_end))
        })
    else {
        return true;
    };
    let list_start = derive + "#[derive(".len();
    let kept: Vec<&str> = bindings[list_start..list_end]
        .split(',')
        .map(str::trim)
        .filter(|d| !d.is_empty() && *d != "Debug")
        .collect();
    let replacement = if kept.is_empty() {
        String::new()
    } else {
        format!("#[derive({})]", kept.join(", "))
    };
    let mut end = list_end + 2;
    if kept.is_empty() && bindings[end..].starts_with('\n') {
        end += 1;
    }
    bindings.replace_range(derive..end, &replacement);
    true
}

/// `enum foo` and `foo` are the same C enum: bindgen reports either, depending on how it is declared.
pub(crate) fn enum_key(name: Option<&str>) -> String {
    let name = name.unwrap_or_default();
    name.strip_prefix("enum ").unwrap_or(name).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_the_debug_of_the_named_struct() {
        let mut out = "#[derive(Debug, Copy, Clone)]\npub struct Holder {\n    pub s: St,\n}\n\
                       #[repr(transparent)]\n#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]\n\
                       pub struct St(pub ::std::os::raw::c_uint);\n"
            .to_owned();
        assert!(strip_derived_debug(&mut out, "St"));
        assert_eq!(
            out,
            "#[derive(Debug, Copy, Clone)]\npub struct Holder {\n    pub s: St,\n}\n\
             #[repr(transparent)]\n#[derive(Copy, Clone, Hash, PartialEq, Eq)]\n\
             pub struct St(pub ::std::os::raw::c_uint);\n"
        );
    }

    #[test]
    fn strips_debug_from_a_multi_line_derive() {
        let mut out = "#[repr(transparent)]\n#[derive(\n    Debug,\n    Copy,\n    strum::Display,\n)]\n\
                       pub struct St(pub u32);\n"
            .to_owned();
        assert!(strip_derived_debug(&mut out, "St"));
        assert_eq!(
            out,
            "#[repr(transparent)]\n#[derive(Copy, strum::Display)]\npub struct St(pub u32);\n"
        );
    }

    #[test]
    fn strip_needs_the_struct_and_leaves_other_derives_alone() {
        let mut out = "#[derive(Debug)]\npub struct Other;\n#[repr(transparent)]\npub struct St(pub u32);\n".to_owned();
        let before = out.clone();
        assert!(strip_derived_debug(&mut out, "St"));
        assert_eq!(out, before);
        assert!(!strip_derived_debug(&mut out, "Missing"));
        assert!(!strip_derived_debug(&mut out, "S"));
    }

    #[test]
    fn render_skips_aliases_in_name() {
        let named = NamedEnum {
            rust_name: "Status".to_owned(),
            values: vec![
                ("Ok".to_owned(), 0),
                ("Success".to_owned(), 0),
                ("Bad".to_owned(), -1),
            ],
        };
        let out = named.render();
        assert!(out.contains(
            "pub const ALL: &'static [Self] = &[Self(0), Self(0), Self(-1)];"
        ));
        assert!(out.contains("            0 => Some(\"Ok\"),\n            -1 => Some(\"Bad\"),\n"));
        assert!(!out.contains("Some(\"Success\")"));
    }
}
