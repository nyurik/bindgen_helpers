# Rust bindgen helpers

[![GitHub repo](https://img.shields.io/badge/github-nyurik/bindgen_helpers-8da0cb?logo=github)](https://github.com/nyurik/bindgen_helpers)
[![crates.io version](https://img.shields.io/crates/v/bindgen_helpers)](https://crates.io/crates/bindgen_helpers)
[![crate usage](https://img.shields.io/crates/d/bindgen_helpers)](https://crates.io/crates/bindgen_helpers)
[![docs.rs status](https://img.shields.io/docsrs/bindgen_helpers)](https://docs.rs/bindgen_helpers)
[![crates.io license](https://img.shields.io/crates/l/bindgen_helpers)](https://github.com/nyurik/bindgen_helpers/blob/main/LICENSE-APACHE)
[![CI build status](https://github.com/nyurik/bindgen_helpers/actions/workflows/ci.yml/badge.svg)](https://github.com/nyurik/bindgen_helpers/actions)
[![Codecov](https://img.shields.io/codecov/c/github/nyurik/bindgen_helpers)](https://app.codecov.io/gh/nyurik/bindgen_helpers)

Utilities for shaping Rust code generated from C headers with [bindgen](https://rust-lang.github.io/rust-bindgen/):
renaming generated items, choosing how C enums are generated (Rust enums, newtypes, bitfields) and renaming their
values, applying regex removals and case conversion to identifiers, and collecting matching integer `#define`
constants into additional Rust enums.

Two crates are published:

* `bindgen_helpers`, a library for `build.rs` scripts and other Rust code. It re-exports bindgen and adds the helpers
  to it. Most of this document is about it.
* `bindgen_helpers_cli`, the `bindgen-helper` command-line tool, documented in [CLI usage](#cli-usage) below. It takes
  bindgen's own arguments, plus a config file with the helper rules, which makes it a fit for bindings checked into a
  repository.

The lower-level `Renamer` type implements bindgen parse callbacks directly for existing bindgen-style build scripts.
For new code, `BindingsBuilder` wraps an already configured bindgen `Builder`, installs the callbacks, runs generation, and writes the final bindings with any helper-generated enums appended.

## Usage

```toml
# Cargo.toml
[build-dependencies]
# Bindgen_helpers re-exports all of bindgen's public API at the root level
# Do not use bindgen directly to avoid some version conflicts
bindgen_helpers = "..."
```

```rust
// build.rs
use bindgen_helpers::{BindingsBuilder, Builder, define_enum, newtype_enum, rustified_enum};

fn main() {
  let builder = Builder::default()
    // in real code, use .header("path/to/header.h")
    .header_contents("test.h", r#"

struct my_struct {
    int a;
};

enum my_enum {
    I_SAID_YES_ENUM,
    I_SAID_NO_ENUM,
    I_SAID_MV_IT_ENUM,
    I_SAID_MV_IT2_ENUM,
};

typedef enum {
    STATUS_OK = 0,
    STATUS_BAD_PARAM = 2,
} status_e;

#define ERR_FOO 1
#define ERR_BAR 2

"#);

  // Wrap the builder with the helper to handle all additional functionality
  // true to report the C items no rule matched as cargo warnings, false to be silent
  let mut helpers = BindingsBuilder::new(builder, true);

  // rename a single item, e.g. a struct, enum, or a typedef
  helpers.rename_item("my_struct", "MyStruct");

  // rename an enum and its values, as a Rust enum: for values only ever passed to C
  rustified_enum!(
    helpers,
    "my_enum" => "MyEnum", // rename the enum itself
    remove: "^I_SAID_",    // optionally any number of "remove" regexes
    remove: "_ENUM$",
    case: Pascal,          // optionally set case convert, defaults to "PascalCase"
    "MV_IT" => "Value1",   // rename a specific value after pattern removal
    "MV_IT2" => "Value2",  // more specific value renames
  );

  // rename an enum and its values, as a newtype: for values that come back from C, which may be unlisted ones.
  // `STATUS_BAD_PARAM` is `Status::BAD_PARAM`. Without `names: false`, its `Debug` would print `BAD_PARAM`.
  newtype_enum!(
    helpers,
    "status_e" => "Status",
    names: false,          // optionally skip the generated `ALL`, `name()` and `Debug`, defaults to true
    remove: "^STATUS_",
  );

  // Collect matching #define constants into an additional Rust enum.
  // Make sure parameters are given in this order. Skipping is ok.
  define_enum!(
    helpers,
    ErrorCode,             // enum name
    r"^ERR_",              // include matching integer defines
    repr = u32,            // optionally override auto-computed repr type
    min: 0,                // optionally include only values >= min
    max: 999,              // optionally include only values <= max
    exclude: "_PRIVATE$",  // optionally exclude matching defines
    sort: Value,           // optionally sort by Name, Value, or ValueDesc
    derive: [Debug, Copy, Clone, PartialEq, Eq],  // optionally override derives
    remove: "^ERR_",       // optionally any number of "remove" regexes
    case: Pascal,          // optionally set case convert, defaults to "PascalCase"
    "FOOBAR" => "FooBar",  // rename specific values after pattern removal, e.g. to fix some special cases that don't follow the general pattern
  );

  let bindings = helpers.into_string().unwrap();
}

//
// This is the approximate code that would be generated by the above:
//

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MyStruct {
  pub a: ::std::os::raw::c_int,
}

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MyEnum {
  Yes = 0,
  No = 1,
  Value1 = 2,
  Value2 = 3,
}

#[repr(transparent)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub struct Status(pub ::std::os::raw::c_uint);
impl Status {
  pub const OK: Status = Status(0);
  pub const BAD_PARAM: Status = Status(2);
}

pub const ERR_FOO: u32 = 1;
pub const ERR_BAR: u32 = 2;

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum ErrorCode {
  /// `ERR_FOO`
  Foo = 1,
  /// `ERR_BAR`
  Bar = 2,
}

```

<!-- This code would generate the actual test output, but it is not stable enough to always run

  // Output the generated code to a string.
  // In real code, use .write_to_file("bindings.rs")
  let mut output = Vec::new();
  bindings.write(Box::new(&mut output)).unwrap();
  let output = String::from_utf8(output).unwrap();

  assert_eq!(output, r##"#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct MyStruct {
    pub a: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of MyStruct"][::std::mem::size_of::<MyStruct>() - 4usize];
    ["Alignment of MyStruct"][::std::mem::align_of::<MyStruct>() - 4usize];
    ["Offset of field: MyStruct::a"][::std::mem::offset_of!(MyStruct, a) - 0usize];
};
#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum MyEnum {
    Yes = 0,
    No = 1,
    Value1 = 2,
    Value2 = 3,
}
"##);
-->

See the list of all [case variants](https://docs.rs/convert_case/latest/convert_case/enum.Case.html) supported by the `convert_case` crate.

## C enums: Rust enums, newtypes and names

Three macros rename a C enum and its values, and each also says how bindgen generates it. They take the same
options, but `rustified_enum!` has no `names`. Their config file tables are `[[rustified_enum]]`, `[[newtype_enum]]`
and `[[bitfield_enum]]`.

* `rustified_enum!`: a Rust `enum`. Use it only for enums whose values never come back from C: a value the header
  does not list, in a Rust `enum`, is undefined behavior.
* `newtype_enum!`: a `#[repr(transparent)]` struct over the C integer with a constant per value. Every value is
  valid. Use it for status codes, event ids and anything else a C library returns.
* `bitfield_enum!`: a newtype with the bit operators, for flags.

Each C enum takes one rule: a second one for the same enum panics, or, in a config file, fails with
`DuplicateEnum`. Only the enums these macros rename get a style. Other enums keep the builder's default (bindgen's constants, unless
you call bindgen's `rustified_enum`, `newtype_enum`, etc. yourself), also when `rename_item` or `rename_many`
renames them.

A newtype enum also gets `names` (`names: false` turns them off; a bitfield enum gets them with `names: true`): a generated `ALL` with every value, a `name()` returning the
constant's name (`None` for a value the header does not list), and a `Debug` that prints it, in place of the one
bindgen derives (structs that contain the enum keep their derived `Debug`). A Rust enum gets its names from a derive
instead, such as [`strum::IntoStaticStr`](https://docs.rs/strum/latest/strum/derive.IntoStaticStr.html). Notes:

* A bitfield value with several flags set has no name, so `READ | WRITE` prints `OpenFlags(3)`.
* A constant named `ALL` or `name` clashes with the generated items: generation fails
  with `NameClashError`, and a `renames` entry fixes it.
* A `names` enum that matches no C enum gets a warning. bindgen names `typedef enum foo {..} foo_t` after the enum,
  `foo`, not the typedef.
* A value hidden with a bindgen annotation (`/** <div rustbindgen hide></div> */`) is still listed in `ALL` and
  `name()`.

```c
typedef enum {
    STATUS_OK = 0,
    STATUS_BAD_PARAM = 2,
    STATUS_TIMEOUT = 7,
} status_e;

enum color { COLOR_RED, COLOR_DARK_GREEN };
```

```rust,ignore
// The values come back from C: a newtype, with names
newtype_enum!(helpers, "status_e" => "Status", remove: "^STATUS_");
// Only ever passed to C: a Rust enum, with names from strum
rustified_enum!(helpers, "color" => "Color", derive: [strum::IntoStaticStr], remove: "^COLOR_");
```

```rust,ignore
// Generated, approximately
#[repr(transparent)]
#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub struct Status(pub ::std::os::raw::c_uint);
impl Status {
    pub const OK: Status = Status(0);
    pub const BAD_PARAM: Status = Status(2);
    pub const TIMEOUT: Status = Status(7);
}
impl Status {
    pub const ALL: &'static [Self] = &[Self(0), Self(2), Self(7)];
    pub const fn name(self) -> Option<&'static str> { /* "OK", "BAD_PARAM", "TIMEOUT", or None */ }
}
impl ::core::fmt::Debug for Status { /* the name, or `Status(99)` */ }

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, strum::IntoStaticStr)]
pub enum Color {
    Red = 0,
    DarkGreen = 1,
}
```

```rust,ignore
assert_eq!(format!("{:?}", Status::BAD_PARAM), "BAD_PARAM");
assert_eq!(format!("{:?}", Status(99)), "Status(99)");
assert_eq!(Status(99).name(), None);
```

Without a `case`, the values of a newtype or bitfield enum keep their C case after the removals (`Status::BAD_PARAM`):
they are associated constants, which Rust names in upper case, so the bindings need no
`#[allow(non_upper_case_globals)]` for them. The variants of a Rust enum are `Pascal` case (`Color::DarkGreen`).
`case: Pascal` (`case = "Pascal"` in a config file) gives Pascal-case constants, `Status::BadParam`, which then need
that `allow`.

### Anonymous types

bindgen names a nested anonymous type after its C parent, even when the parent is renamed: the union in
`typedef struct { int kind; union { int id; float value; } u; } request_t;` is `request_t__bindgen_ty_1`. When the
parent is renamed, the helpers name it after the Rust name instead, `{parent}Anon{n}` by default: `Request` and
`RequestAnon1`. Change the template with `set_anonymous_name(Some("{parent}Union{n}"))` (`anonymous_name` in a config
file), or keep bindgen's names with `None` (`anonymous_name = ""`). An exact `rename_item` of the anonymous type wins.

### Upgrading from 0.6

**`rename_enum!` is now three macros, one per style.** 0.6's `rename_enum!` always generated a Rust `enum`, and
its name did not say so. It still works, with the same output, but it is deprecated: the compiler warns at each use,
and a config file with `[[rename_enum]]` prints a warning when loaded. Replace it with the macro for where the enum's
values come from:

| 0.6 (deprecated) | 0.8 | Use it for |
|---|---|---|
| `rename_enum!(h, "c" => "R", ..)` | `rustified_enum!(h, "c" => "R", ..)`: the same output | values only ever passed to C |
| | `newtype_enum!(h, "c" => "R", ..)` | values that come back from C, such as status codes |
| | `bitfield_enum!(h, "c" => "R", ..)` | flags |
| `[[rename_enum]]` | `[[rustified_enum]]`, `[[newtype_enum]]` or `[[bitfield_enum]]` | the same |

The options are the same as before, plus `derive: [..]` on all three and `names` on the newtypes. A Rust `enum`
holding a value its header does not list is undefined behavior, so for an enum whose values come back from C,
`newtype_enum!` is the safe choice. Its values keep their C case (`Status::BAD_PARAM`). It also gets `names` by
default: a generated `ALL`, `name()`, and a `Debug` that prints `BAD_PARAM` instead of `Status(2)`. `names: false`
turns them off.

**Only the enum macros choose an enum's style.** 0.6 made every enum that any rule renamed a Rust `enum`, also those
renamed by `rename_item` or `rename_many`. Those enums now keep the builder's default style (bindgen's constants,
unless you configure another):

```c
enum foo_status { FOO_STATUS_OK, FOO_STATUS_ERR };
```

```rust,ignore
helpers.rename_many(Regex::new("foo_.*").unwrap(), IdentRenamer {
    remove: Some(vec![Regex::new("^foo_").unwrap()]),
    case: Some(Case::Pascal),
    ..IdentRenamer::default()
});
// 0.6: pub enum Status { FOO_STATUS_OK = 0, FOO_STATUS_ERR = 1 }
// 0.8: pub const Status_FOO_STATUS_OK: Status = 0; pub type Status = c_uint; ...
```

To keep the 0.6 output, ask bindgen for a Rust enum, or give the enum a rule of its own:

```rust,ignore
// The same rename_many, with the 0.6 output
Builder::default().header("foo.h").rustified_enum("foo_.*")
// Or a rule per enum: `Status::Ok`, `Status::Err`
rustified_enum!(helpers, "foo_status" => "Status", remove: "^FOO_STATUS_");
```

**Using a `Renamer` without `BindingsBuilder`.** Let the renamer set the enum styles, and pass the generated code
through `finish`. It appends the `#define` enums (what `render_define_enums()` returned) and the names of `names`
enums. A `names` enum has no `Debug` without it.

```rust,ignore
// 0.6
let bindings = builder.rustified_enum(renamer.get_regex_str()).parse_callbacks(Box::new(renamer.clone())).generate()?;
let code = bindings.to_string() + &renamer.render_define_enums();
// 0.8
let bindings = renamer.apply_enum_styles(builder).parse_callbacks(Box::new(renamer.clone())).generate()?;
let code = renamer.finish(bindings.to_string())?;
```

**Anonymous types get Rust names.** When `request_t` is renamed `Request`, its anonymous union is `RequestAnon1`,
not `request_t__bindgen_ty_1` (see [Anonymous types](#anonymous-types)). To keep bindgen's names, call
`helpers.set_anonymous_name(None)`, or set `anonymous_name = ""` in a config file. `Renamer::default()` now equals
`Renamer::new(false)`, which names them too.

**One rule per C enum.** A second rule for the same enum now panics, or, in a config file, fails with
`DuplicateEnum`. 0.6 accepted it and mixed the two: the type name from one rule, the values from the other.

**Rules for anonymous enum values now apply.** `rename_enum_val(None, ..)`, and `[[rename_enum_value]]` without
`enum_match`, rename the values of an enum without a name, such as `enum { FOO_A, FOO_B };`. In 0.6 they did
nothing, because bindgen reports such an enum by clang's spelling, `enum (unnamed at foo.h:1:1)`. If you have such a
rule, check the constants it now renames.

**An enum macro takes a C name, not a regex.** The macros and the config file now escape it. 0.6 put it into the
value-renaming regex as is, so a name with regex characters, such as `.`, also renamed the values of other enums.

**The enum macros call a `rename_enum` method** on their target, where 0.6's `rename_enum!` called `rename_item`
and `rename_enum_val`. `Renamer` and `BindingsBuilder` have it; a type of your own passed to a macro needs one too.

**Config structs.** `RenameEnumConfig` is replaced by `RustifiedEnumConfig` and `NewtypeEnumConfig`, the types of
the new `rustified_enum`, `newtype_enum` and `bitfield_enum` fields. `HelperConfig::rename_enum` is now a deprecated
`Vec<RustifiedEnumConfig>`, and `HelperConfig` has a new `anonymous_name`. Loading a TOML file is unaffected; code that builds these structs with a
struct literal must set the new fields, or use `..HelperConfig::default()`.

**From 0.7**, which was out only briefly: `style` is gone, so a `rename_enum!` or `[[rename_enum]]` with a `style`
fails to compile or load. `style: newtype` (or `bitfield`, `rust`) becomes `newtype_enum!` (or `bitfield_enum!`,
`rustified_enum!`), and `[[rename_enum]]` with `style` becomes the table of that name. A 0.7 newtype without
`names: true` needs `names: false` to keep its output.

## Features

* `config` loads helper rules from a TOML file, see below. Off by default.
* `logging`, `prettyplease`, and `runtime` turn on the bindgen features of the same names, and are on by default, as in
  bindgen. To link libclang statically, turn off the default features and enable bindgen's `static` feature in your own
  `bindgen` dependency, as `static` cannot be combined with `runtime`.

## Config files from `build.rs`

Helper rules can also be loaded from the same TOML file used by the CLI. This keeps larger rename and `#define` enum setups out of `build.rs` while still letting `build.rs` configure bindgen itself. This requires the `config` feature, which adds the `serde` and `toml` dependencies:

```toml
[build-dependencies]
bindgen_helpers = { version = "0.6", features = ["config"] }
```

```rust,ignore
// build.rs
use std::{env, path::PathBuf};

use bindgen_helpers::{BindingsBuilder, Builder};

fn main() -> Result<(), Box<dyn std::error::Error>> {
  println!("cargo:rerun-if-changed=wrapper.h");
  println!("cargo:rerun-if-changed=bindgen-helper.toml");

  let helpers = BindingsBuilder::with_config_file(
    Builder::default().header("wrapper.h"),
    "bindgen-helper.toml",
  )?;

  let out_path = PathBuf::from(env::var("OUT_DIR")?);
  helpers.write_to_file(out_path.join("bindings.rs"))?;
  Ok(())
}
```

Use normal bindgen `Builder` methods for bindgen behavior such as headers, allowlists, blocklists, clang args, and layout tests. Use the helper TOML file only for `bindgen_helpers` customizations.

## CLI usage

The separate `bindgen_helpers_cli` package provides a `bindgen-helper` executable. Install it with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall bindgen_helpers_cli
```

Or build it from source with Cargo:

```sh
cargo install bindgen_helpers_cli
```

It accepts the same arguments as the upstream `bindgen` CLI and adds one helper-specific option, `--helper-config <PATH>` (or `--helper-config=<PATH>`), which may be given once. Arguments after `--` are passed to clang untouched. Note that `bindgen-helper --help` only lists the upstream `bindgen` options.

```sh
bindgen-helper wrapper.h \
  -o src/bindings.rs \
  --helper-config bindgen-helper.toml \
  --allowlist-function '^foo_.*' \
  --allowlist-type '^Foo.*' \
  -- -Iinclude -DFOO=1
```

If `--helper-config` is omitted, `bindgen-helper` behaves like plain `bindgen`. Bindgen itself does not have a general config file for its own options, so continue to use normal bindgen CLI flags for headers, output, allowlists, blocklists, clang args, layout tests, and other bindgen behavior. The same helper TOML file works with both `BindingsBuilder::with_config_file` in `build.rs` and `bindgen-helper --helper-config`. The config is validated before bindgen opens the `-o` file, so an invalid config leaves existing bindings untouched. Unknown keys are errors.

CLI generation is useful when you check generated bindings into the repository or refresh them in CI. A `build.rs` script remains a better fit when bindings need to be generated as part of target-specific Cargo builds.

Example helper config:

```toml
debug = false
# Name anonymous types of renamed parents; "" keeps bindgen's names
anonymous_name = "{parent}Anon{n}"

[[rename_item]]
c = "my_struct"
rust = "MyStruct"

[[rename_many]]
match = "foo_.*"
remove = ["^foo_"]
case = "Pascal"

[[rustified_enum]]
c = "my_enum"
rust = "MyEnum"
derive = ["strum::IntoStaticStr"]
remove = ["^I_SAID_", "_ENUM$"]
case = "Pascal"    # the default for a Rust enum
renames = { "MV_IT" = "Value1", "MV_IT2" = "Value2" }

[[newtype_enum]]
c = "status_e"
rust = "Status"
names = true       # the default for a newtype; for a bitfield it is false
derive = ["Default"]
remove = ["^STATUS_"]
case = "none"      # the default for a newtype or bitfield: keep the case

[[bitfield_enum]]
c = "open_flags"
rust = "OpenFlags"
remove = ["^OPEN_"]

[[rename_enum_value]]
enum_match = "^(enum )?anonymous_or_special$"
remove = ["^SPECIAL_"]
case = "Pascal"
renames = { "ERR" = "Error" }

[[define_enum]]
name = "ErrorCode"
match = "^ERR_"
repr = "u32"
min = 0
max = 999
exclude = ["_PRIVATE$"]
sort = "Value"
derive = ["Debug", "Copy", "Clone", "PartialEq", "Eq"]
remove = ["^ERR_"]
case = "Pascal"
renames = { "WOULD_BLOCK" = "WouldBlock" }
```

For enum variants and define-backed enum variants, `case` defaults to `Pascal` to match the macro helpers, except for the constants of a `[[newtype_enum]]` or `[[bitfield_enum]]`, which keep their case. Set `case = "none"` to preserve the identifier after removals and explicit renames.

## Development

* This project is easier to develop with [just](https://github.com/casey/just#readme), a modern alternative to `make`.
  Install it with `cargo install just`.
* To get a list of available commands, run `just`.
* To run tests, use `just test`.
* When updating dependencies, make sure to run `just msrv-check` to update `Cargo.msrv.lock` with the minimum supported Rust version that works with the new dependencies.

## License

Licensed under either of

* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)
  at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the
Apache-2.0 license, shall be dual-licensed as above, without any
additional terms or conditions.
