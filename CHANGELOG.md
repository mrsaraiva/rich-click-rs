# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.1] - 2026-12-23

### Fixed
- Normalized CRLF line endings in `ffi/header_generation.rs` so Windows CI
  FFI builds pass header drift verification.

## [2.0.0] - 2026-12-23

### Added
- `rich-click-snapshot-renderer` and `rich-click-ffi` standalone C ABI with
  generated `ffi/include/rich_click.h`, typed config descriptors, and
  multi-language bindings.
- End-to-end test `decodes_and_renders_live_click_rs_extended_snapshots`
  verifying live `click-rs` command snapshots, root/subcommand help bundles,
  and subcommand error bundles.
- Prebuilt C/C++ FFI release tarballs (`rich-click-ffi-<version>-<target>.tar.gz`)
  and `SHA256SUMS` in `.github/workflows/release.yml`.

### Fixed
- Aligned `snapshot-renderer/src/decode.rs` with `click-rs`'s extended CSB 1.0
  format (`RECORD_COMMAND_TREE` fields `1..=9`, `RECORD_COMMAND_NODE` fields
  `1..=23` including optional `name`, `help`, `epilog`, `short_help`,
  `options_metavar`, `add_help_option`, etc., `RECORD_PARAMETER` extended
  fields `1..=37` with `RECORD_TYPE_DESCRIPTOR` and `RECORD_OPTION_SPELLING`,
  `RECORD_REGISTRATION` fields `1..=6`, `RECORD_HELP_BUNDLE`, and
  `RECORD_ERROR_BUNDLE`) while preserving backward compatibility with legacy
  minimal fixtures.
- Unified `rich-rs` dependency to registry `1.5.0` across root,
  `snapshot-renderer`, and `ffi`, eliminating duplicate `rich-rs` versions in
  `ffi/Cargo.lock` so `--locked` passes cleanly.
- Fixed clippy lints in `ffi/src/selected_renderer_v1.rs`.

### Changed
- Bumped `click-rs` dependency to `2.0.0` and crate version to `2.0.0`.

## [1.0.2] - 2026-06-13

### Fixed
- `main_rich_group` and `main_rich_group_with_errors`: `Exit{0}` arm now checks
  `get_version_output_from_args` before falling through to rich help rendering, so
  `--version` prints the version string instead of the help text.

### Added
- Regression test asserting a group with a version-metavar option prints the
  version string on `--version`, not help text (via `RichCliRunner`).

## [1.0.1] - 2026-06-12

### Added
- Rich help rendering now applies to SUBCOMMAND `--help`, not only the root:
  `main_rich_group` / `main_rich_group_with_errors` install a rich
  `HelpRenderer` into the context chain via the new click-rs 1.0.2 hook
  (`build_rich_help_renderer`, `make_rich_group_context`). Command-group
  panels (`RichHelpConfig::command_groups`) are therefore reachable from
  every help path.

### Changed
- click-rs dependency raised to 1.0.2 (required for the help-renderer hook).

### Added
- Optional prompt metadata in option help output (`show_prompt`, prompt label strings).
- Optional parameter source suffix for error output (`errors_show_param_source`, format string).
- `RichCliRunner` wrapper for rich help/error output in tests.

## [0.1.0] - 2026-02-04

### Added
- Core rich-click scaffolding and public entry points (`main_rich_command`, `main_rich_group`).
- Theme system with config loader, defaults, env var support, and theme listing.
- Rich help rendering: usage, help text, panels (options/commands/arguments), and tables.
- Rich markup/markdown rendering options with paragraph linebreak controls.
- Option/command grouping and metadata sections (envvar/default/required/metavar).
- Alias metadata support in help output.
- Rich error rendering and helper entry points.
- Example suite parity runner plus ANSI parity runner (normalized for visual diffs).
- Gap inventory documentation for tracking parity issues.

### Fixed
- Help text styling and spacing aligned with Python rich-click.
- Table column sizing, padding, and panel title spacing aligned with Python rich-click.
- Metavar/default/help rendering parity for options and arguments.
- Slim theme layout parity (compact list format and default formatting).

### Tests
- Phase 1–3 parity harness for Python rich-click comparisons.
- Example parity checks for Python vs Rust outputs.
