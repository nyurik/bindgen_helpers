use std::fmt::Write as _;
use std::sync::{Arc, Mutex, PoisonError};

use crate::{IdentRenamer, Regex};

/// Collect matching integer `#define` constants and render a Rust enum for them.
///
/// Bindgen still emits the matched constants as usual, unless an allowlist or
/// a blocklist leaves them out. The rendered enum does not refer to them: its
/// discriminants are the macro values, e.g. `Foo = 1`, with a `(value as repr)`
/// cast when an explicit [`with_repr`](Self::with_repr) cannot hold the value.
///
/// Rust rejects an enum whose variants share a discriminant (error E0081), so
/// when several matching macros have the same value, e.g. aliases such as
/// `ERR_AGAIN` and `ERR_WOULD_BLOCK`, keep only one of them with
/// [`exclude`](Self::exclude).
#[derive(Debug, Clone)]
pub struct DefineEnum {
    enum_name: String,
    repr: Option<String>,
    matcher: Regex,
    exclude: Vec<Regex>,
    sort: Option<DefineEnumSort>,
    derives: Option<Vec<String>>,
    min: Option<i64>,
    max: Option<i64>,
    variant_renamer: IdentRenamer,
    values: Arc<Mutex<Vec<DefineEnumValue>>>,
}

/// Sort order for define-backed enum variants.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum DefineEnumSort {
    /// Sort by the rendered Rust variant name.
    Name,
    /// Sort by the integer macro value.
    Value,
    /// Sort by the integer macro value in reverse order.
    ValueDesc,
}

#[derive(Debug, Clone)]
struct DefineEnumValue {
    const_name: String,
    variant_name: String,
    value: i64,
}

impl DefineEnum {
    /// Create a new define-backed Rust enum collector.
    #[must_use]
    pub fn new(
        enum_name: impl Into<String>,
        matcher: Regex,
        variant_renamer: IdentRenamer,
    ) -> Self {
        Self {
            enum_name: enum_name.into(),
            repr: None,
            matcher,
            exclude: Vec::new(),
            sort: None,
            derives: None,
            min: None,
            max: None,
            variant_renamer,
            values: Arc::default(),
        }
    }

    /// Set an explicit `repr` for the generated enum.
    #[must_use]
    pub fn with_repr(mut self, repr: impl Into<String>) -> Self {
        self.repr = Some(repr.into());
        self
    }

    /// Exclude matching macro names from this enum.
    #[must_use]
    pub fn exclude(mut self, matcher: Regex) -> Self {
        self.exclude.push(matcher);
        self
    }

    /// Sort generated enum variants.
    #[must_use]
    pub fn sort(mut self, sort: DefineEnumSort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Set derives for the generated enum.
    #[must_use]
    pub fn derives(mut self, derives: Vec<String>) -> Self {
        self.derives = Some(derives);
        self
    }

    /// Include only values greater than or equal to `min`.
    #[must_use]
    pub fn min(mut self, min: i64) -> Self {
        self.min = Some(min);
        self
    }

    /// Include only values less than or equal to `max`.
    #[must_use]
    pub fn max(mut self, max: i64) -> Self {
        self.max = Some(max);
        self
    }

    /// Return true if this enum should include the given macro name.
    #[must_use]
    fn is_match(&self, name: &str) -> bool {
        self.matcher.is_match(name)
            && !self.exclude.iter().any(|re| re.is_match(name))
    }

    fn record_macro(&self, name: &str, value: i64) {
        let value = DefineEnumValue {
            const_name: name.to_owned(),
            variant_name: self.variant_renamer.apply(name),
            value,
        };

        self.values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(value);
    }

    pub(crate) fn record_matching_macro(&self, name: &str, value: i64) {
        if self.is_match(name)
            && self.min.map_or(true, |v| value >= v)
            && self.max.map_or(true, |v| value <= v)
        {
            self.record_macro(name, value);
        }
    }

    /// Render the collected constants as a Rust enum.
    ///
    /// Returns an empty string if no matching constants were collected.
    #[must_use]
    pub fn render(&self) -> String {
        let mut values = self
            .values
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if values.is_empty() {
            return String::new();
        }

        match self.sort {
            Some(DefineEnumSort::Name) => {
                values.sort_by(|a, b| a.variant_name.cmp(&b.variant_name));
            }
            Some(DefineEnumSort::Value) => {
                values.sort_by_key(|v| v.value);
            }
            Some(DefineEnumSort::ValueDesc) => {
                values.sort_by_key(|b| std::cmp::Reverse(b.value));
            }
            None => {}
        }

        let repr = self
            .repr
            .as_deref()
            .unwrap_or_else(|| repr_for_values(values.iter().map(|v| v.value)));
        let mut derives = self.derives.as_ref().map_or_else(
            || ["Debug", "Clone", "Copy", "Hash", "PartialEq", "Eq"].join(", "),
            |v| v.join(", "),
        );
        if !derives.is_empty() {
            derives = format!("#[derive({derives})]\n");
        }
        let mut output = format!(
            "\n#[repr({repr})]\n{derives}pub enum {} {{\n",
            self.enum_name
        );
        for value in &values {
            let DefineEnumValue {
                const_name,
                variant_name,
                value,
            } = value;
            // Writing to a String cannot fail
            let _ = writeln!(output, "    /// `{const_name}`");
            let _ = if fits_repr(*value, repr) {
                writeln!(output, "    {variant_name} = {value},")
            } else {
                // Same conversion as C, e.g. -1 to 0xFFFF_FFFF for `u32`
                writeln!(
                    output,
                    "    {variant_name} = ({value}_i64 as {repr}),"
                )
            };
        }
        output.push_str("}\n");
        output
    }
}

/// Whether `value` is in the range of the integer type `repr`, so that it can be a discriminant as is.
fn fits_repr(value: i64, repr: &str) -> bool {
    let (min, max) = match repr {
        "i8" => (i128::from(i8::MIN), i128::from(i8::MAX)),
        "i16" => (i128::from(i16::MIN), i128::from(i16::MAX)),
        "i32" => (i128::from(i32::MIN), i128::from(i32::MAX)),
        "i64" | "i128" => return true,
        "u8" => (0, i128::from(u8::MAX)),
        "u16" => (0, i128::from(u16::MAX)),
        "u32" => (0, i128::from(u32::MAX)),
        "u64" | "u128" => return value >= 0,
        // Platform-dependent or unknown types: let the cast decide
        _ => return false,
    };
    (min..=max).contains(&i128::from(value))
}

fn repr_for_values(values: impl Iterator<Item = i64>) -> &'static str {
    let (min, max) = values.fold((i64::MAX, i64::MIN), |(min, max), value| {
        (min.min(value), max.max(value))
    });

    if min < 0 {
        if min < i64::from(i32::MIN) || max > i64::from(i32::MAX) {
            "i64"
        } else {
            "i32"
        }
    } else if max > i64::from(u32::MAX) {
        "u64"
    } else {
        "u32"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Case;

    #[test]
    fn test_render_is_repeatable() {
        let define_enum = DefineEnum::new(
            "ErrorCode",
            Regex::new("^ERR_").unwrap(),
            IdentRenamer::default_case(Case::Pascal),
        );
        define_enum.record_matching_macro("ERR_FOO", 1);

        let rendered = define_enum.render();

        assert_eq!(define_enum.render(), rendered);
        assert!(rendered.contains(
            "\
/// `ERR_FOO`
    ErrFoo = 1,
"
        ));
    }

    #[test]
    fn test_render_casts_values_outside_explicit_repr() {
        let define_enum = DefineEnum::new(
            "ErrorCode",
            Regex::new("^ERR_").unwrap(),
            IdentRenamer::default_case(Case::Pascal),
        )
        .with_repr("u8");
        define_enum.record_matching_macro("ERR_OK", 255);
        define_enum.record_matching_macro("ERR_BIG", 256);
        define_enum.record_matching_macro("ERR_NEG", -1);

        let rendered = define_enum.render();

        assert!(rendered.contains("ErrOk = 255,"));
        assert!(rendered.contains("ErrBig = (256_i64 as u8),"));
        assert!(rendered.contains("ErrNeg = (-1_i64 as u8),"));
    }

    #[test]
    fn test_fits_repr() {
        assert!(fits_repr(-1, "i8"));
        assert!(!fits_repr(-1, "u64"));
        assert!(fits_repr(i64::MAX, "u64"));
        assert!(!fits_repr(i64::from(u32::MAX) + 1, "u32"));
        assert!(fits_repr(i64::MIN, "i128"));
        assert!(!fits_repr(0, "usize"));
        assert!(fits_repr(i64::from(i16::MIN), "i16"));
        assert!(!fits_repr(i64::from(i16::MAX) + 1, "i16"));
        assert!(fits_repr(i64::from(u16::MAX), "u16"));
        assert!(!fits_repr(-1, "u16"));
    }

    #[test]
    fn test_render_empty_without_values() {
        let define_enum = DefineEnum::new(
            "ErrorCode",
            Regex::new("^ERR_").unwrap(),
            IdentRenamer::default_case(Case::Pascal),
        );

        assert_eq!(define_enum.render(), "");
    }

    #[test]
    fn test_infers_signed_repr_widths() {
        assert_eq!(
            repr_for_values([-1, i64::from(i32::MAX)].into_iter()),
            "i32"
        );
        assert_eq!(
            repr_for_values([i64::from(i32::MIN) - 1].into_iter()),
            "i64"
        );
    }

    #[test]
    fn test_infers_large_unsigned_repr() {
        assert_eq!(
            repr_for_values([i64::from(u32::MAX) + 1].into_iter()),
            "u64"
        );
    }
}
