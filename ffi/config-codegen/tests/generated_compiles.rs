#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "../../src/config_descriptor_generated.rs"]
mod generated;

use std::mem::{align_of, size_of};
use std::process::Command;
use std::{fs, path::PathBuf};

use generated::{
    GENERATED_CONFIG_ENUM_VALUE_COUNT, GENERATED_CONFIG_ENUM_VALUES, GENERATED_CONFIG_FIELD_COUNT,
    GENERATED_CONFIG_FIELDS, GENERATED_CONFIG_LIMIT_CONFIG_BYTES,
    GENERATED_CONFIG_LIMIT_GROUP_ITEM_REFERENCES, GENERATED_CONFIG_LIMIT_STYLE_BYTES,
    GENERATED_CONFIG_SCHEMA_SHA256, GENERATED_CONFIG_THEME_COUNT, GENERATED_CONFIG_THEMES,
    RICH_CLICK_CONFIG_STATE_ABSENT, RICH_CLICK_CONFIG_STATE_INHERIT,
    RichClickConfigBoolInputCellDescriptor, RichClickConfigInputDescriptor,
    RichClickConfigPatchDescriptor, RichClickConfigUtf8ViewDescriptor,
    RichClickResolvedConfigDescriptor,
};
use sha2::{Digest, Sha256};

#[test]
fn checked_in_descriptor_exactly_matches_regenerated_rustfmt_output() {
    let status = Command::new(env!("CARGO_BIN_EXE_generate-config-descriptor"))
        .arg("--check")
        .status()
        .expect("run descriptor generator drift check");
    assert!(status.success());
}

#[test]
fn enum_inventory_is_the_exact_independently_pinned_v1_set() {
    let expected: [(&str, &[&str]); 10] = [
        ("align", &["left", "center", "right"]),
        (
            "box_kind",
            &[
                "ascii",
                "ascii2",
                "ascii-double-head",
                "square",
                "square-double-head",
                "minimal",
                "minimal-heavy-head",
                "minimal-double-head",
                "simple",
                "simple-head",
                "simple-heavy",
                "horizontals",
                "rounded",
                "heavy",
                "heavy-edge",
                "heavy-head",
                "double",
                "double-edge",
                "markdown",
            ],
        ),
        (
            "color_system_mode",
            &["auto", "standard", "eight-bit", "true-color", "none"],
        ),
        ("color_theme", &["default", "solarized", "nord", "magenta2"]),
        (
            "command_column",
            &["name", "aliases", "name-with-aliases", "help"],
        ),
        ("command_help_section", &["help", "deprecated"]),
        ("format_theme", &["box", "nu", "slim", "modern"]),
        (
            "option_column",
            &[
                "required",
                "opt-long",
                "opt-short",
                "opt-all",
                "opt-long-metavar",
                "opt-all-metavar",
                "metavar",
                "metavar-short",
                "help",
            ],
        ),
        (
            "option_help_section",
            &[
                "help",
                "deprecated",
                "envvar",
                "default",
                "required",
                "metavar",
                "range",
                "prompt",
            ],
        ),
        ("text_markup", &["ansi", "rich", "markdown", "none"]),
    ];
    let expected = expected
        .into_iter()
        .flat_map(|(enum_name, values)| {
            values
                .iter()
                .enumerate()
                .map(move |(id, value_name)| (enum_name, *value_name, id as u32))
        })
        .collect::<Vec<_>>();
    let actual = GENERATED_CONFIG_ENUM_VALUES
        .iter()
        .map(|value| (value.enum_name, value.value_name, value.value))
        .collect::<Vec<_>>();
    assert_eq!(GENERATED_CONFIG_ENUM_VALUE_COUNT, 62);
    assert_eq!(actual, expected);
}

#[test]
fn rich_field_metadata_and_theme_cartesian_product_are_projected() {
    assert_eq!(GENERATED_CONFIG_LIMIT_CONFIG_BYTES, 1_048_576);
    assert_eq!(GENERATED_CONFIG_LIMIT_GROUP_ITEM_REFERENCES, 65_536);
    assert_eq!(GENERATED_CONFIG_LIMIT_STYLE_BYTES, 4_096);
    assert_eq!(GENERATED_CONFIG_THEME_COUNT, 16);
    assert_eq!(
        GENERATED_CONFIG_THEMES,
        &[
            "default-box",
            "default-nu",
            "default-slim",
            "default-modern",
            "solarized-box",
            "solarized-nu",
            "solarized-slim",
            "solarized-modern",
            "nord-box",
            "nord-nu",
            "nord-slim",
            "nord-modern",
            "magenta2-box",
            "magenta2-nu",
            "magenta2-slim",
            "magenta2-modern",
        ]
    );
    let console = &GENERATED_CONFIG_FIELDS[0];
    assert_eq!(console.path, "console.color_system");
    assert_eq!(console.default_json, "\"auto\"");
    assert_eq!(console.limit_json, None);
    assert_eq!(console.validators, &["closed_enum_domain"]);
    assert_eq!(console.preset_owner, "baseline");
    let style = GENERATED_CONFIG_FIELDS
        .iter()
        .find(|field| field.path == "usage.style")
        .unwrap();
    assert_eq!(style.default_json, "\"yellow\"");
    assert_eq!(style.limit_json, Some("{\"bytes\":4096}"));
    assert_eq!(
        style.validators,
        &["strict_utf8", "max_bytes", "rich_style_grammar"]
    );
    assert_eq!(style.preset_owner, "color");
}

#[test]
fn generated_descriptors_compile_as_a_self_contained_c_layout_module() {
    let input = RichClickConfigInputDescriptor::default();
    let patch = RichClickConfigPatchDescriptor::default();
    let resolved = RichClickResolvedConfigDescriptor::default();

    assert_eq!(GENERATED_CONFIG_FIELD_COUNT, 152);
    let schema = fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schema/rich_click_config.json"),
    )
    .expect("read canonical schema");
    assert_eq!(
        GENERATED_CONFIG_SCHEMA_SHA256,
        format!("{:x}", Sha256::digest(schema))
    );
    assert_eq!(
        input.ledger.console.width.state,
        RICH_CLICK_CONFIG_STATE_INHERIT
    );
    assert_eq!(
        patch.patch.console.width.state,
        RICH_CLICK_CONFIG_STATE_ABSENT
    );
    assert_eq!(input.abi_size as usize, size_of_val(&input));
    assert_eq!(patch.abi_size as usize, size_of_val(&patch));
    assert_eq!(resolved.abi_size as usize, size_of_val(&resolved));
    assert_eq!(size_of::<RichClickConfigUtf8ViewDescriptor>(), 16);
    assert_eq!(align_of::<RichClickConfigUtf8ViewDescriptor>(), 8);
    assert_eq!(size_of::<RichClickConfigBoolInputCellDescriptor>(), 32);
    assert_eq!(align_of::<RichClickConfigBoolInputCellDescriptor>(), 8);
}
