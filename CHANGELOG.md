# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.1](https://github.com/nyurik/bindgen_helpers/compare/v0.8.0...v0.8.1) - 2026-12-05

### Other

- README intro names both published crates ([#60](https://github.com/nyurik/bindgen_helpers/pull/60))

## [0.8.0](https://github.com/nyurik/bindgen_helpers/compare/v0.7.0...v0.8.0) - 2026-12-05

0.7.0 was out for a day, so this entry covers everything since 0.6. The README's
[Upgrading from 0.6](README.md#upgrading-from-06) has before-and-after examples for each change.

### Upgrading from 0.6

- **One macro per enum style.** `rustified_enum!` generates a Rust `enum`, as 0.6's `rename_enum!` did: use it for
  values only ever passed to C. `newtype_enum!` generates a newtype with a constant per value, so a value the header
  does not list stays valid: use it for values that come back from C, such as status codes. `bitfield_enum!` is a
  newtype with the bit operators, for flags. The config tables are `[[rustified_enum]]`, `[[newtype_enum]]` and
  `[[bitfield_enum]]`. `rename_enum!` and `[[rename_enum]]` still work, with 0.6's output, but they are deprecated
  and warn.
- **Only those macros choose an enum's style.** 0.6 made every enum that any rule renamed a Rust `enum`, also those
  renamed by `rename_item` or `rename_many`. Those enums now keep the builder's default style. To keep a Rust enum,
  rename it with `rustified_enum!`, or call `rustified_enum` on the bindgen builder.
- **Code that uses a `Renamer` without `BindingsBuilder`** calls `renamer.apply_enum_styles(builder)` instead of
  `.rustified_enum(renamer.get_regex_str())`, and passes the generated code through `renamer.finish(code)`, which
  appends the `#define` enums and the generated names.
- **Anonymous types of renamed parents get Rust names**: `request_t__bindgen_ty_1` is `RequestAnon1` when
  `request_t` is renamed `Request`. `set_anonymous_name(None)`, or `anonymous_name = ""` in a config file, keeps
  bindgen's names.
- **One rule per C enum.** A second rule for the same enum panics, or fails with `DuplicateEnum` in a config file.
- **Rules for anonymous enum values now apply.** `rename_enum_val(None, ..)` and `[[rename_enum_value]]` without
  `enum_match` did nothing in 0.6; they now rename the values of an enum without a name, so their output changes.
- **An enum macro takes a C name, not a regex**: the macros and the config file escape it.
- **The enum macros call a `rename_enum` method** on their target. `Renamer` and `BindingsBuilder` have it; a type of
  your own passed to a macro needs one.
- **Config structs**: `RenameEnumConfig` is replaced by `RustifiedEnumConfig` and `NewtypeEnumConfig`, and
  `HelperConfig` has new fields. Loading a TOML file is unaffected; a struct literal must set the new fields, or use
  `..HelperConfig::default()`.

### Upgrading from 0.7

- `style` is gone: `rename_enum!` with `style: newtype` (or `bitfield`, `rust`) becomes `newtype_enum!` (or
  `bitfield_enum!`, `rustified_enum!`), and `[[rename_enum]]` with `style` becomes the table of that name.
- `names` is on by default for a newtype: a 0.7 newtype without `names: true` needs `names: false` to keep its
  output.
- The `UnknownStyle` and `NamesNeedNewtype` config errors are removed.

### Added

- [**breaking**] rustified_enum!, newtype_enum! and bitfield_enum!; deprecate rename_enum! ([#57](https://github.com/nyurik/bindgen_helpers/pull/57))

### Fixed

- `rename_enum_val(None, ..)` and `[[rename_enum_value]]` without `enum_match` rename the values of anonymous enums
  ([#59](https://github.com/nyurik/bindgen_helpers/pull/59))

### Other

- meaningful coverage gaps, and a fix for anonymous enum values ([#59](https://github.com/nyurik/bindgen_helpers/pull/59))

## [0.7.0](https://github.com/nyurik/bindgen_helpers/compare/v0.6.2...v0.7.0) - 2026-12-04

Replaced by 0.8.0 a day later: its `style` option is now a macro per style. Upgrading from 0.6, read 0.8.0 instead.

### Breaking changes

See [Upgrading from 0.6](README.md#upgrading-from-06) for before-and-after examples.

- **Only `rename_enum` chooses an enum's style.** 0.6 made every enum that any rule renamed (`rename_item`,
  `rename_many`) a Rust `enum`, which is undefined behavior when C returns a value the header does not list. Such an
  enum now keeps the builder's default style. To keep a Rust enum, rename it with `rename_enum` (its `style` defaults
  to `rust`), or call `rustified_enum` on the bindgen builder.
- **Direct `Renamer` users** call `renamer.apply_enum_styles(builder)` instead of
  `.rustified_enum(renamer.get_regex_str())`, and pass the generated code through `renamer.finish(code)`, which
  appends the `#define` enums and the generated names. `BindingsBuilder` does both.
- **Anonymous types of renamed parents get Rust names**: `request_t__bindgen_ty_1` is `RequestAnon1` when
  `request_t` is renamed `Request`. `set_anonymous_name(None)`, or `anonymous_name = ""` in a config file, keeps
  bindgen's names. `Renamer::default()` now equals `Renamer::new(false)`, which names them.
- **`rename_enum` takes a C name, not a regex**: the macro and the config file now escape it. 0.6 put it into the
  value-renaming regex as is, so a name with regex characters also renamed the values of other enums.
- **`rename_enum!` calls a `rename_enum` method** on the target, instead of `rename_item` and `rename_enum_val`.
  `Renamer` and `BindingsBuilder` have it; a custom type passed to the macro needs one.
- **Config structs have new fields**: `HelperConfig::anonymous_name`, and `style`, `names` and `derives` on
  `RenameEnumConfig`. Code that builds them with a struct literal adds the fields or uses `..Default::default()`
  (`HelperConfig`); parsing a TOML file is unaffected.

### Added

- [**breaking**] enum styles, generated names and anonymous type names ([#56](https://github.com/nyurik/bindgen_helpers/pull/56))

### Other

- *(deps)* bump toml from 1.2.1+spec-1.1.0 to 1.2.2+spec-1.1.0 in the all-cargo-version-updates group ([#55](https://github.com/nyurik/bindgen_helpers/pull/55))
- Update README.md
- limit job run time with timeout-minutes ([#53](https://github.com/nyurik/bindgen_helpers/pull/53))

## [0.6.2](https://github.com/nyurik/bindgen_helpers/compare/v0.6.1...v0.6.2) - 2026-11-19

### Added

- bindgen-helper as a CLI tool ([#42](https://github.com/nyurik/bindgen_helpers/pull/42))
- generate enums from C #define constants ([#38](https://github.com/nyurik/bindgen_helpers/pull/38))

### Fixed

- *(deps)* bound bindgen to <0.74 ([#50](https://github.com/nyurik/bindgen_helpers/pull/50))

### Other

- let release PRs pass the MSRV check ([#52](https://github.com/nyurik/bindgen_helpers/pull/52))
- release the CLI with the library, with binaries for six targets ([#51](https://github.com/nyurik/bindgen_helpers/pull/51))
- codecov project status off; justfile update uses cargo-upgrade ([#49](https://github.com/nyurik/bindgen_helpers/pull/49))
- [pre-commit.ci] pre-commit autoupdate ([#47](https://github.com/nyurik/bindgen_helpers/pull/47))
- fix justfile cargo binstall
- let rust fmt indent .rs files
- disallow mem leaking in code
- ignore CARGO_BUILD_WARNINGS in cargo-install
- use Rust 1.97 cargo warnings
- update .gitignore
- *(deps)* bump the all-actions-version-updates group across 1 directory with 2 updates ([#45](https://github.com/nyurik/bindgen_helpers/pull/45))
- update dependencies ([#43](https://github.com/nyurik/bindgen_helpers/pull/43))
- add descending value sort option ([#39](https://github.com/nyurik/bindgen_helpers/pull/39))
- add download counter to readme
- set release-plz CI ([#22](https://github.com/nyurik/bindgen_helpers/pull/22))
- validate if published in CI ([#21](https://github.com/nyurik/bindgen_helpers/pull/21))
- More rework of CI and justfiles ([#18](https://github.com/nyurik/bindgen_helpers/pull/18))
- coverage, updates ([#11](https://github.com/nyurik/bindgen_helpers/pull/11))
- Upgrade deps, use `Case<'static>`, lints ([#10](https://github.com/nyurik/bindgen_helpers/pull/10))
- Minor updates ([#7](https://github.com/nyurik/bindgen_helpers/pull/7))
- lints
- Reexport bindgen api to avoid conflicts ([#5](https://github.com/nyurik/bindgen_helpers/pull/5))
- regexset removals ([#3](https://github.com/nyurik/bindgen_helpers/pull/3))
- Update README.md
- Update README.md
- shields
- readme
- init

## [0.6.1](https://github.com/nyurik/bindgen_helpers/compare/v0.6.0...v0.6.1) - 2026-05-01

### Other

- add descending value sort option ([#39](https://github.com/nyurik/bindgen_helpers/pull/39))

## [0.6.0](https://github.com/nyurik/bindgen_helpers/compare/v0.5.1...v0.6.0) - 2026-05-01

### What's New
- generate enums from C #define constants ([#38](https://github.com/nyurik/bindgen_helpers/pull/38))

### Other
- improvements to CI and linting

## [0.5.1](https://github.com/nyurik/bindgen_helpers/compare/v0.5.0...v0.5.1) - 2025-10-01

### Other

- use automatic crates.io token
- add more linting
- *(just)* minor justfile cleanup
- *(ci)* improve cargo-install recipe
- *(ci)* disable telemetry in workflow
- improve get-create-field in justfile
- Bump actions/checkout from 4 to 5 in the all-actions-version-updates group ([#31](https://github.com/nyurik/bindgen_helpers/pull/31))
- *(ci)* format dependabot.yml
- [pre-commit.ci] pre-commit autoupdate ([#28](https://github.com/nyurik/bindgen_helpers/pull/28))
- *(ci)* do not fail ci on codecov
- *(ci)* update ci
- format Cargo.toml ([#29](https://github.com/nyurik/bindgen_helpers/pull/29))

## [0.4.6](https://github.com/nyurik/bindgen_helpers/compare/v0.4.5...v0.4.6) - 2025-06-11

### Other

- restrict bindgen to last non-breaking
- use release-plz token in dependabot ci

## [0.4.5](https://github.com/nyurik/bindgen_helpers/compare/v0.4.4...v0.4.5) - 2025-06-08

### Other

- consolidate release CI, dedup release and PR ([#25](https://github.com/nyurik/bindgen_helpers/pull/25))

## [0.4.4](https://github.com/nyurik/bindgen_helpers/compare/v0.4.3...v0.4.4) - 2025-06-06

- refactored CI, enabled release automation
