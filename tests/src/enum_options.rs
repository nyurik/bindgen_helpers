use bindgen_helpers::{
    bitfield_enum, newtype_enum, rustified_enum, BindingsBuilder, Builder,
    EnumOptions, EnumStyle, HelperConfig, HelperConfigError, IdentRenamer,
    Regex, Renamer,
};
use insta::assert_snapshot;

use crate::builder;

/// A C library's status codes: they come back from C, so a value this header does not list must stay valid.
const STATUS_H: &str = r"
typedef enum {
    STATUS_OK = 0,
    STATUS_SUCCESS = 0,
    STATUS_BAD_PARAM = 2,
    STATUS_TIMEOUT = 7,
} status_e;
";

#[test]
fn newtype_with_names() {
    let mut helpers = builder(STATUS_H);
    newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_");

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    impl Status {
        pub const OK: Status = Status(0);
        pub const SUCCESS: Status = Status(0);
        pub const BAD_PARAM: Status = Status(2);
        pub const TIMEOUT: Status = Status(7);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Status(pub ::std::os::raw::c_uint);

    impl Status {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(0), Self(0), Self(2), Self(7)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                0 => Some("OK"),
                2 => Some("BAD_PARAM"),
                7 => Some("TIMEOUT"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Status {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Status").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn newtype_with_pascal_case_constants() {
    let mut helpers = builder(STATUS_H);
    newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_", case: Pascal);

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    impl Status {
        pub const Ok: Status = Status(0);
        pub const Success: Status = Status(0);
        pub const BadParam: Status = Status(2);
        pub const Timeout: Status = Status(7);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Status(pub ::std::os::raw::c_uint);

    impl Status {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(0), Self(0), Self(2), Self(7)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                0 => Some("Ok"),
                2 => Some("BadParam"),
                7 => Some("Timeout"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Status {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Status").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn bitfield_with_names() {
    let mut helpers = builder(
        r"
enum open_flags {
    OPEN_READ = 1,
    OPEN_WRITE = 2,
};
",
    );
    bitfield_enum!(helpers, "open_flags" => "OpenFlags", names: true, remove: "^OPEN_");

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    impl OpenFlags {
        pub const READ: OpenFlags = OpenFlags(1);
        pub const WRITE: OpenFlags = OpenFlags(2);
    }
    impl ::std::ops::BitOr<OpenFlags> for OpenFlags {
        type Output = Self;
        #[inline]
        fn bitor(self, other: Self) -> Self {
            OpenFlags(self.0 | other.0)
        }
    }
    impl ::std::ops::BitOrAssign for OpenFlags {
        #[inline]
        fn bitor_assign(&mut self, rhs: OpenFlags) {
            self.0 |= rhs.0;
        }
    }
    impl ::std::ops::BitAnd<OpenFlags> for OpenFlags {
        type Output = Self;
        #[inline]
        fn bitand(self, other: Self) -> Self {
            OpenFlags(self.0 & other.0)
        }
    }
    impl ::std::ops::BitAndAssign for OpenFlags {
        #[inline]
        fn bitand_assign(&mut self, rhs: OpenFlags) {
            self.0 &= rhs.0;
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct OpenFlags(pub ::std::os::raw::c_uint);

    impl OpenFlags {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(1), Self(2)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                1 => Some("READ"),
                2 => Some("WRITE"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for OpenFlags {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("OpenFlags").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn rust_enum_with_derives() {
    let mut helpers = builder(
        r"
enum color {
    COLOR_RED,
    COLOR_DARK_GREEN,
};
",
    );
    rustified_enum!(helpers, "color" => "Color", derive: [strum::IntoStaticStr, serde::Serialize], remove: "^COLOR_");

    assert_snapshot!(helpers.into_string().unwrap(), @"
    #[repr(u32)]
    #[derive(
        Debug,
        Copy,
        Clone,
        Hash,
        PartialEq,
        Eq,
        strum :: IntoStaticStr,
        serde :: Serialize,
    )]
    pub enum Color {
        Red = 0,
        DarkGreen = 1,
    }
    ");
}

#[test]
#[should_panic(expected = "`names` needs the newtype or bitfield style")]
fn names_need_a_newtype() {
    // `rustified_enum!` has no `names` option; the method checks it.
    let mut helpers = builder(STATUS_H);
    helpers.rename_enum(
        "status_e",
        "Status",
        IdentRenamer::default(),
        EnumOptions::new(EnumStyle::Rust).names(true),
    );
}

/// A request with an anonymous union, and one nested in it.
const REQUEST_H: &str = r"
typedef struct {
    int kind;
    union {
        int id;
        struct { short x; short y; } point;
    } u;
} request_t;
";

#[test]
fn anonymous_types_are_named_after_their_renamed_parent() {
    let mut helpers = builder(REQUEST_H);
    helpers.rename_item("request_t", "Request");

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    #[repr(C)]
    #[derive(Copy, Clone)]
    pub struct Request {
        pub kind: ::std::os::raw::c_int,
        pub u: RequestAnon1,
    }
    #[repr(C)]
    #[derive(Copy, Clone)]
    pub union RequestAnon1 {
        pub id: ::std::os::raw::c_int,
        pub point: RequestAnon1Anon1,
    }
    #[repr(C)]
    #[derive(Debug, Copy, Clone)]
    pub struct RequestAnon1Anon1 {
        pub x: ::std::os::raw::c_short,
        pub y: ::std::os::raw::c_short,
    }
    #[allow(clippy::unnecessary_operation, clippy::identity_op)]
    const _: () = {
        ["Size of RequestAnon1Anon1"]
            [::std::mem::size_of::<RequestAnon1Anon1>() - 4usize];
        ["Alignment of RequestAnon1Anon1"]
            [::std::mem::align_of::<RequestAnon1Anon1>() - 2usize];
        ["Offset of field: RequestAnon1Anon1::x"]
            [::std::mem::offset_of!(RequestAnon1Anon1, x) - 0usize];
        ["Offset of field: RequestAnon1Anon1::y"]
            [::std::mem::offset_of!(RequestAnon1Anon1, y) - 2usize];
    };
    #[allow(clippy::unnecessary_operation, clippy::identity_op)]
    const _: () = {
        ["Size of RequestAnon1"][::std::mem::size_of::<RequestAnon1>() - 4usize];
        ["Alignment of RequestAnon1"]
            [::std::mem::align_of::<RequestAnon1>() - 4usize];
        ["Offset of field: RequestAnon1::id"]
            [::std::mem::offset_of!(RequestAnon1, id) - 0usize];
        ["Offset of field: RequestAnon1::point"]
            [::std::mem::offset_of!(RequestAnon1, point) - 0usize];
    };
    #[allow(clippy::unnecessary_operation, clippy::identity_op)]
    const _: () = {
        ["Size of Request"][::std::mem::size_of::<Request>() - 8usize];
        ["Alignment of Request"][::std::mem::align_of::<Request>() - 4usize];
        ["Offset of field: Request::kind"]
            [::std::mem::offset_of!(Request, kind) - 0usize];
        ["Offset of field: Request::u"]
            [::std::mem::offset_of!(Request, u) - 4usize];
    };
    "#);
}

#[test]
fn anonymous_names_follow_the_template_and_exact_renames_win() {
    let mut helpers = builder(REQUEST_H);
    helpers.rename_item("request_t", "Request");
    helpers.rename_item("request_t__bindgen_ty_1", "RequestTarget");
    helpers.set_anonymous_name(Some("{parent}Part{n}"));

    let out = helpers.into_string().unwrap();
    assert!(out.contains("pub union RequestTarget {"), "{out}");
    assert!(out.contains("pub struct RequestTargetPart1 {"), "{out}");
}

#[test]
fn anonymous_names_can_be_turned_off() {
    let mut helpers = builder(REQUEST_H);
    helpers.rename_item("request_t", "Request");
    helpers.set_anonymous_name(None);

    let out = helpers.into_string().unwrap();
    assert!(out.contains("pub union request_t__bindgen_ty_1 {"), "{out}");
}

fn config(toml: &str) -> Result<BindingsBuilder, HelperConfigError> {
    let config: HelperConfig = toml::from_str(toml).unwrap();
    BindingsBuilder::with_config(
        Builder::default()
            .header_contents("test.h", &format!("{STATUS_H}{REQUEST_H}"))
            .disable_header_comment(),
        &config,
    )
}

#[test]
fn config_has_every_enum_option() {
    let helpers = config(
        r#"
anonymous_name = "{parent}Union{n}"

[[rename_item]]
c = "request_t"
rust = "Request"

[[newtype_enum]]
c = "status_e"
rust = "Status"
remove = ["^STATUS_"]
derive = ["Default"]
"#,
    )
    .unwrap();

    let out = helpers.into_string().unwrap();
    assert!(
        out.contains("pub const BAD_PARAM: Status = Status(2);"),
        "{out}"
    );
    assert!(
        out.contains("#[derive(Copy, Clone, Hash, PartialEq, Eq, Default)]"),
        "{out}"
    );
    assert!(
        out.contains("pub const fn name(self) -> Option<&'static str>"),
        "{out}"
    );
    assert!(out.contains("pub union RequestUnion1 {"), "{out}");
}

#[test]
fn config_has_no_names_on_a_rust_enum() {
    let error = toml::from_str::<HelperConfig>(
        "\
[[rustified_enum]]
c = 'status_e'
rust = 'Status'
names = true
",
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("unknown field `names`"),
        "{error}"
    );
}

#[test]
fn config_accepts_the_0_6_rename_enum_table_as_a_rust_enum() {
    let helpers = config(
        "\
[[rename_enum]]
c = 'status_e'
rust = 'Status'
remove = ['^STATUS_']
",
    )
    .unwrap();
    let out = helpers.into_string().unwrap();
    assert!(
        out.contains(
            "\
pub enum Status {
    Ok = 0,"
        ),
        "{out}"
    );
}

#[test]
fn config_rejects_the_0_7_style_key() {
    let error = toml::from_str::<HelperConfig>(
        "\
[[rename_enum]]
c = 'status_e'
rust = 'Status'
style = 'newtype'
",
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("unknown field `style`"),
        "{error}"
    );
}

#[test]
#[allow(deprecated)]
fn the_0_6_rename_enum_macro_is_rustified_enum() {
    let generate = |rename: fn(&mut BindingsBuilder)| {
        let mut helpers = builder(STATUS_H);
        rename(&mut helpers);
        helpers.into_string().unwrap()
    };
    let old = generate(|h| {
        bindgen_helpers::rename_enum!(h, "status_e" => "Status", remove: "^STATUS_", "OK" => "Fine");
    });
    let new = generate(|h| {
        rustified_enum!(h, "status_e" => "Status", remove: "^STATUS_", "OK" => "Fine");
    });
    assert_eq!(old, new);
    assert_snapshot!(old, @"
    impl Status {
        pub const Success: Status = Status::Fine;
    }
    #[repr(u32)]
    #[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
    pub enum Status {
        Fine = 0,
        BadParam = 2,
        Timeout = 7,
    }
    ");
}

#[test]
fn config_newtype_names_can_be_turned_off_and_bitfield_names_on() {
    let config: HelperConfig = toml::from_str(
        r#"
[[newtype_enum]]
c = "status_e"
rust = "Status"
names = false

[[bitfield_enum]]
c = "open_flags"
rust = "OpenFlags"
names = true
"#,
    )
    .unwrap();
    let helpers = BindingsBuilder::with_config(
        Builder::default()
            .header_contents(
                "test.h",
                &format!("{STATUS_H}enum open_flags {{ OPEN_READ = 1, OPEN_WRITE = 2 }};"),
            )
            .disable_header_comment(),
        &config,
    )
    .unwrap();

    let out = helpers.into_string().unwrap();
    assert!(!out.contains("impl ::core::fmt::Debug for Status"), "{out}");
    assert!(
        out.contains("impl ::core::fmt::Debug for OpenFlags"),
        "{out}"
    );
}

#[test]
fn config_can_turn_anonymous_names_off() {
    let helpers = config(
        "\
anonymous_name = ''
[[rename_item]]
c = 'request_t'
rust = 'Request'
",
    )
    .unwrap();
    assert!(helpers
        .into_string()
        .unwrap()
        .contains("pub union request_t__bindgen_ty_1 {"));
}

#[test]
fn structs_containing_a_names_enum_keep_their_debug() {
    let mut helpers =
        builder(&format!("{STATUS_H}struct holder {{ status_e status; }};"));
    newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_");

    let out = helpers.into_string().unwrap();
    assert!(
        out.contains(
            "\
#[derive(Debug, Copy, Clone)]
pub struct holder {"
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "\
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub struct Status("
        ),
        "{out}"
    );
    assert_eq!(
        out.matches("impl ::core::fmt::Debug for Status").count(),
        1,
        "{out}"
    );
}

#[test]
fn all_lists_values_even_when_bindgen_renames_a_keyword_constant() {
    let mut helpers = builder("enum kw { loop = 0, type = 1 };");
    newtype_enum!(helpers, "kw" => "Kw");

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    impl Kw {
        pub const loop_: Kw = Kw(0);
        pub const type_: Kw = Kw(1);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Kw(pub ::std::os::raw::c_uint);

    impl Kw {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(0), Self(1)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                0 => Some("loop"),
                1 => Some("type"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Kw {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Kw").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn an_enum_left_out_by_the_allowlist_gets_no_names() {
    let mut helpers = BindingsBuilder::new(
        Builder::default()
            .header_contents("test.h", &format!("{STATUS_H}int answer(void);"))
            .allowlist_function("answer")
            .disable_header_comment(),
        false,
    );
    newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_");

    let out = helpers.into_string().unwrap();
    assert!(!out.contains("Status"), "{out}");
}

#[test]
fn a_renamer_used_twice_records_each_value_once() {
    let mut renamer = Renamer::new(false);
    newtype_enum!(renamer, "status_e" => "Status", remove: "^STATUS_");
    let generate = || {
        let mut out = Vec::new();
        renamer
            .apply_enum_styles(Builder::default())
            .header_contents("test.h", STATUS_H)
            .disable_header_comment()
            .parse_callbacks(Box::new(renamer.clone()))
            .generate()
            .unwrap()
            .write(Box::new(&mut out))
            .unwrap();
        renamer.finish(String::from_utf8(out).unwrap()).unwrap()
    };
    let first = generate();
    assert_eq!(generate(), first);
    assert_snapshot!(first, @r#"
    impl Status {
        pub const OK: Status = Status(0);
        pub const SUCCESS: Status = Status(0);
        pub const BAD_PARAM: Status = Status(2);
        pub const TIMEOUT: Status = Status(7);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Status(pub ::std::os::raw::c_uint);

    impl Status {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(0), Self(0), Self(2), Self(7)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                0 => Some("OK"),
                2 => Some("BAD_PARAM"),
                7 => Some("TIMEOUT"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Status {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Status").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn a_constant_named_like_a_generated_item_is_an_error() {
    let mut helpers = builder("enum flags { FLAG_NONE = 0, FLAG_ALL = 3 };");
    bitfield_enum!(helpers, "flags" => "Flags", names: true, remove: "^FLAG_");

    let error = helpers.into_string().unwrap_err();
    assert_snapshot!(error, @"enum `Flags`: its constant `ALL` clashes with the generated `ALL`; rename it (`renames`)");
}

#[test]
fn default_and_new_renamers_name_anonymous_types_alike() {
    for mut renamer in [Renamer::default(), Renamer::new(false)] {
        renamer.rename_item("request_t", "Request");
        let mut out = Vec::new();
        renamer
            .apply_enum_styles(Builder::default())
            .header_contents("test.h", REQUEST_H)
            .parse_callbacks(Box::new(renamer.clone()))
            .generate()
            .unwrap()
            .write(Box::new(&mut out))
            .unwrap();
        assert!(String::from_utf8(out)
            .unwrap()
            .contains("pub union RequestAnon1 {"));
    }
}

#[test]
fn a_style_applies_to_its_own_enum_only() {
    // bindgen anchors its enum patterns (`^(..)$`): `status` does not reach `status_flags`.
    let mut helpers = builder(
        "\
enum status { S_OK };
enum status_flags { F_A = 1 };",
    );
    newtype_enum!(helpers, "status" => "Status", names: false, remove: "^S_");

    assert_snapshot!(helpers.into_string().unwrap(), @"
    impl Status {
        pub const OK: Status = Status(0);
    }
    #[repr(transparent)]
    #[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Status(pub ::std::os::raw::c_uint);
    pub const status_flags_F_A: status_flags = 1;
    pub type status_flags = ::std::os::raw::c_uint;
    ");
}

#[test]
fn a_renamer_reused_on_another_header_lists_only_its_values() {
    let mut renamer = Renamer::new(false);
    newtype_enum!(renamer, "status_e" => "Status", remove: "^STATUS_");
    let generate = |header: &str| {
        let mut out = Vec::new();
        renamer
            .apply_enum_styles(Builder::default())
            .header_contents("test.h", header)
            .disable_header_comment()
            .parse_callbacks(Box::new(renamer.clone()))
            .generate()
            .unwrap()
            .write(Box::new(&mut out))
            .unwrap();
        renamer.finish(String::from_utf8(out).unwrap()).unwrap()
    };
    generate(STATUS_H);
    let other = generate("typedef enum { STATUS_READY = 5 } status_e;");
    assert_snapshot!(other, @r#"
    impl Status {
        pub const READY: Status = Status(5);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Status(pub ::std::os::raw::c_uint);

    impl Status {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(5)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                5 => Some("READY"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Status {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Status").field(&self.0).finish(),
            }
        }
    }
    "#);
}

#[test]
fn config_rejects_two_rules_for_one_enum() {
    for second in [
        "newtype_enum",
        "bitfield_enum",
        "rustified_enum",
        "rename_enum",
    ] {
        let error = config(&format!(
            "\
[[newtype_enum]]
c = 'status_e'
rust = 'Status'

[[{second}]]
c = 'status_e'
rust = 'Other'
"
        ))
        .unwrap_err();
        assert!(
            matches!(&error, HelperConfigError::DuplicateEnum(c) if c == "status_e"),
            "{second}: {error}"
        );
    }
}

#[test]
#[should_panic(expected = "enum `status_e` is renamed twice")]
fn a_second_rule_for_one_enum_panics() {
    let mut helpers = builder(STATUS_H);
    newtype_enum!(helpers, "status_e" => "Status");
    rustified_enum!(helpers, "status_e" => "Other");
}

#[test]
fn values_of_an_anonymous_enum_are_renamed() {
    let mut helpers = builder("enum { FOO_FIRST = 1, FOO_SECOND = 2 };");
    // `None`: the rule for enums without a name
    helpers.rename_enum_val(
        None,
        IdentRenamer {
            remove: Some(vec![Regex::new("^FOO_").unwrap()]),
            ..IdentRenamer::default()
        },
    );

    assert_snapshot!(helpers.into_string().unwrap(), @"
    pub const FIRST: _bindgen_ty_1 = 1;
    pub const SECOND: _bindgen_ty_1 = 2;
    pub type _bindgen_ty_1 = ::std::os::raw::c_uint;
    ");
}

#[test]
fn config_renames_values_of_an_anonymous_enum() {
    let config: HelperConfig = toml::from_str(
        "\
[[rename_enum_value]]
remove = ['^FOO_']
",
    )
    .unwrap();
    let helpers = BindingsBuilder::with_config(
        Builder::default()
            .header_contents(
                "test.h",
                "enum { FOO_FIRST = 1, FOO_SECOND = 2 };",
            )
            .disable_header_comment(),
        &config,
    )
    .unwrap();

    assert_snapshot!(helpers.into_string().unwrap(), @"
    pub const First: _bindgen_ty_1 = 1;
    pub const Second: _bindgen_ty_1 = 2;
    pub type _bindgen_ty_1 = ::std::os::raw::c_uint;
    ");
}

#[test]
fn names_of_negative_values() {
    let mut helpers = builder(
        "typedef enum { ERR_FAIL = -1, ERR_OK = 0, ERR_BUSY = 2 } err_e;",
    );
    newtype_enum!(helpers, "err_e" => "Err", remove: "^ERR_");

    assert_snapshot!(helpers.into_string().unwrap(), @r#"
    impl Err {
        pub const FAIL: Err = Err(-1);
        pub const OK: Err = Err(0);
        pub const BUSY: Err = Err(2);
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Hash, PartialEq, Eq)]
    pub struct Err(pub ::std::os::raw::c_int);

    impl Err {
        /// Every value of the C enum, in header order (aliases included).
        pub const ALL: &'static [Self] = &[Self(-1), Self(0), Self(2)];

        /// The name of the constant with this value, or `None` for a value the C header does not list.
        #[must_use]
        pub const fn name(self) -> Option<&'static str> {
            match self.0 {
                -1 => Some("FAIL"),
                0 => Some("OK"),
                2 => Some("BUSY"),
                _ => None,
            }
        }
    }

    impl ::core::fmt::Debug for Err {
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self.name() {
                Some(name) => f.write_str(name),
                None => f.debug_tuple("Err").field(&self.0).finish(),
            }
        }
    }
    "#);
}
