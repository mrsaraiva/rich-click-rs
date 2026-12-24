use rich_click_snapshot_renderer::{
    DecodeErrorCode, ParameterKind, RenderFailureCode, RenderKind, RenderOptions, Snapshot,
    SnapshotLimits, capabilities, render_snapshot,
};

const CANARY_CHILD: &str = "RICH_CLICK_SNAPSHOT_CANARY_CHILD";

fn fixture(source: &str) -> Vec<u8> {
    let source = source.trim();
    assert_eq!(source.len() % 2, 0);
    source
        .as_bytes()
        .chunks_exact(2)
        .map(|digits| {
            let digits = std::str::from_utf8(digits).unwrap();
            u8::from_str_radix(digits, 16).unwrap()
        })
        .collect()
}

fn help_fixture() -> Vec<u8> {
    // Generated from click-rs's live tests/bindings_core.rs canonical CLI.
    fixture(include_str!("fixtures/canonical_help.hex"))
}

fn command_fixture() -> Vec<u8> {
    // Generated directly from SnapshotArtifact::from_command on the canonical CLI.
    fixture(include_str!("fixtures/canonical_command.hex"))
}

fn error_fixture() -> Vec<u8> {
    // Generated from the missing-NAME outcome of the same canonical CLI.
    fixture(include_str!("fixtures/canonical_error.hex"))
}

fn unicode_help_fixture() -> Vec<u8> {
    // Generated from click-rs's live SnapshotArtifact encoder with Unicode parameters.
    fixture(include_str!("fixtures/unicode_help.hex"))
}

fn hidden_help_fixture() -> Vec<u8> {
    // Generated from live Click with one visible and one hidden parameter of each kind.
    fixture(include_str!("fixtures/hidden_help.hex"))
}

fn repeated_heading_epilog_fixture() -> Vec<u8> {
    // Generated from live Click with a no-help argument and repeated epilog headings.
    fixture(include_str!("fixtures/epilog_help.hex"))
}

#[test]
fn canonical_help_renders_owned_plain_and_ansi_bytes_deterministically() {
    let bytes = help_fixture();
    let options = RenderOptions::default();
    let first = render_snapshot(&bytes, SnapshotLimits::default(), options).unwrap();
    let second = render_snapshot(&bytes, SnapshotLimits::default(), options).unwrap();

    assert_eq!(first, second);
    assert_eq!(first.kind, RenderKind::Help);
    assert!(first.plain.starts_with("╭".as_bytes()));
    assert!(String::from_utf8_lossy(&first.plain).contains("bindings-core"));
    assert!(String::from_utf8_lossy(&first.plain).contains("--shout"));
    assert!(String::from_utf8_lossy(&first.plain).contains("--help"));
    assert!(first.ansi.windows(2).any(|window| window == b"\x1b["));
    assert!(
        !first
            .plain
            .windows(bytes.len())
            .any(|window| window == bytes)
    );
}

#[test]
fn canonical_error_renders_a_structured_rich_panel() {
    let bytes = error_fixture();
    let rendered = render_snapshot(
        &bytes,
        SnapshotLimits::default(),
        RenderOptions {
            width: 72,
            ..RenderOptions::default()
        },
    )
    .unwrap();
    let plain = String::from_utf8(rendered.plain).unwrap();

    assert_eq!(rendered.kind, RenderKind::Error);
    assert!(plain.contains("Error · exit 2"));
    assert!(plain.contains("Missing argument NAME"));
    assert!(rendered.ansi.windows(2).any(|window| window == b"\x1b["));
}

#[test]
fn canonical_command_decodes_but_has_no_render_outcome() {
    let bytes = command_fixture();
    let Snapshot::Command(command) = Snapshot::decode(&bytes, SnapshotLimits::default()).unwrap()
    else {
        panic!("canonical command fixture decoded as another kind");
    };

    assert_eq!(command.root_id(), 1);
    assert_eq!(command.nodes().len(), 2);
    assert_eq!(command.parameters().len(), 2);
    assert_eq!(command.registrations().len(), 1);
    let option = &command.parameters()[0];
    assert_eq!(option.id, 1);
    assert_eq!(option.owner_command_id, 2);
    assert_eq!(option.kind, ParameterKind::Option);
    assert_eq!(option.declaration_index, 0);
    assert_eq!(option.name, "shout");
    assert_eq!(option.spellings, ["--shout"]);
    assert_eq!(option.help.as_deref(), Some("Uppercase the greeting."));
    assert!(!option.required);
    assert_eq!(option.metavar, "");
    assert_eq!(option.type_label, "boolean");
    assert!(!option.hidden);
    let argument = &command.parameters()[1];
    assert_eq!(argument.id, 2);
    assert_eq!(argument.owner_command_id, 2);
    assert_eq!(argument.kind, ParameterKind::Argument);
    assert_eq!(argument.declaration_index, 1);
    assert_eq!(argument.name, "name");
    assert!(argument.spellings.is_empty());
    assert!(argument.required);
    assert_eq!(argument.metavar, "NAME");
    assert_eq!(argument.type_label, "TEXT");
    assert!(!argument.hidden);
    assert_eq!(
        render_snapshot(&bytes, SnapshotLimits::default(), RenderOptions::default())
            .unwrap_err()
            .code(),
        RenderFailureCode::UnsupportedArtifact
    );
}

#[test]
fn decode_limits_are_enforced_before_rendering() {
    let bytes = help_fixture();
    let limits = SnapshotLimits {
        max_total_bytes: bytes.len() - 1,
        ..SnapshotLimits::default()
    };
    let error = render_snapshot(&bytes, limits, RenderOptions::default()).unwrap_err();

    assert_eq!(error.code(), RenderFailureCode::Decode);
    let rich_click_snapshot_renderer::RenderError::Decode(error) = error else {
        unreachable!();
    };
    assert_eq!(error.code(), DecodeErrorCode::LimitExceeded);
}

#[test]
fn record_and_string_limits_reject_the_canonical_fixture() {
    let bytes = help_fixture();
    let record_error = Snapshot::decode(
        &bytes,
        SnapshotLimits {
            max_records: 4,
            ..SnapshotLimits::default()
        },
    )
    .unwrap_err();
    let string_error = Snapshot::decode(
        &bytes,
        SnapshotLimits {
            max_string_bytes: 32,
            ..SnapshotLimits::default()
        },
    )
    .unwrap_err();

    assert_eq!(record_error.code(), DecodeErrorCode::LimitExceeded);
    assert_eq!(string_error.code(), DecodeErrorCode::LimitExceeded);
}

#[test]
fn malformed_and_unsupported_artifacts_are_rejected_without_passthrough() {
    let bytes = help_fixture();
    for length in 0..bytes.len() {
        assert!(Snapshot::decode(&bytes[..length], SnapshotLimits::default()).is_err());
    }

    let mut unsupported = bytes.clone();
    unsupported[14..16].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(
        Snapshot::decode(&unsupported, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::UnsupportedKind
    );

    let mut invalid_utf8 = bytes;
    replace_first(&mut invalid_utf8, b"Usage:", 0xff);
    assert_eq!(
        Snapshot::decode(&invalid_utf8, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::InvalidUtf8
    );
}

#[test]
fn invalid_console_options_fail_structurally() {
    let error = render_snapshot(
        &error_fixture(),
        SnapshotLimits::default(),
        RenderOptions {
            width: 19,
            ..RenderOptions::default()
        },
    )
    .unwrap_err();

    assert_eq!(error.code(), RenderFailureCode::InvalidOptions);
}

#[test]
fn terminal_controls_in_rendered_snapshot_fields_are_rejected() {
    let mut help = help_fixture();
    replace_first(&mut help, b"Usage:", b'\x1b');
    assert_invalid_content(&help);

    let mut error = error_fixture();
    replace_first(&mut error, b"Usage:", b'\x07');
    assert_invalid_content(&error);

    let mut name = help_fixture();
    replace_first(&mut name, b"greet", b'\r');
    assert_invalid_content(&name);

    let mut parameter_help = help_fixture();
    replace_first(&mut parameter_help, b"Uppercase", b'\x1b');
    assert_invalid_content(&parameter_help);

    let mut spelling = help_fixture();
    replace_first_at(&mut spelling, b"--shout", 1, b'\x07');
    assert_invalid_content(&spelling);

    let plain = render_snapshot(
        &help_fixture(),
        SnapshotLimits::default(),
        RenderOptions::default(),
    )
    .unwrap()
    .plain;
    assert!(
        !plain
            .iter()
            .any(|byte| matches!(byte, b'\x1b' | b'\x07' | b'\r'))
    );
}

fn replace_first(bytes: &mut [u8], needle: &[u8], replacement: u8) {
    replace_first_at(bytes, needle, 0, replacement);
}

fn replace_first_at(bytes: &mut [u8], needle: &[u8], within: usize, replacement: u8) {
    let offset = bytes
        .windows(needle.len())
        .position(|window| window == needle)
        .expect("crafted snapshot source exists");
    bytes[offset + within] = replacement;
}

fn assert_invalid_content(bytes: &[u8]) {
    let error =
        render_snapshot(bytes, SnapshotLimits::default(), RenderOptions::default()).unwrap_err();
    assert_eq!(error.code(), RenderFailureCode::InvalidContent);
}

#[test]
fn rendered_output_is_preflight_bounded() {
    let error = render_snapshot(
        &help_fixture(),
        SnapshotLimits::default(),
        RenderOptions {
            max_output_bytes: 16,
            ..RenderOptions::default()
        },
    )
    .unwrap_err();

    assert_eq!(error.code(), RenderFailureCode::LimitExceeded);
}

#[test]
fn semantic_parameter_tables_are_rendered_from_live_help_records() {
    let rendered = render_snapshot(
        &help_fixture(),
        SnapshotLimits::default(),
        RenderOptions::default(),
    )
    .unwrap();
    let plain = String::from_utf8(rendered.plain).unwrap();

    assert!(plain.contains("greet"));
    assert!(plain.contains("Options"));
    assert!(plain.contains("--shout"));
    assert!(plain.contains("boolean"));
    assert!(plain.contains("Uppercase the greeting."));
    assert_eq!(plain.matches("Uppercase the greeting.").count(), 1);
    assert!(plain.contains("Arguments"));
    assert!(plain.contains("NAME · TEXT"));
    assert!(plain.contains("Name to greet."));
    assert_eq!(plain.matches("Name to greet.").count(), 1);
    assert_eq!(plain.matches("Show this message and exit.").count(), 1);

    let capabilities = capabilities();

    assert!(capabilities.authoritative_help_text);
    assert!(capabilities.command_graph);
    assert!(capabilities.semantic_parameter_tables);
}

#[test]
fn unicode_parameter_tables_are_deterministic_and_preserve_text() {
    let bytes = unicode_help_fixture();
    let first =
        render_snapshot(&bytes, SnapshotLimits::default(), RenderOptions::default()).unwrap();
    let second =
        render_snapshot(&bytes, SnapshotLimits::default(), RenderOptions::default()).unwrap();
    let plain = String::from_utf8(first.plain.clone()).unwrap();

    assert_eq!(first, second);
    assert!(plain.contains("--label"));
    assert!(plain.contains("ÉTIQUETTE"));
    assert!(plain.contains("Précis café for the résumé."));
    assert!(plain.contains("entrée"));
    assert!(plain.contains("ENTRÉE · TEXT"));
    assert!(plain.contains("Nom de l’entrée."));
    assert!(plain.contains("Examples: unicode --label café entrée."));
}

#[test]
fn parameter_vectors_and_boolean_payloads_are_bounded_and_canonical() {
    let vector_error = Snapshot::decode(
        &unicode_help_fixture(),
        SnapshotLimits {
            max_vector_elements: 1,
            ..SnapshotLimits::default()
        },
    )
    .unwrap_err();
    assert_eq!(vector_error.code(), DecodeErrorCode::LimitExceeded);

    let mut invalid_bool = help_fixture();
    let header = [8, 0, 8, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
    let payload = invalid_bool
        .windows(header.len())
        .position(|window| window == header)
        .expect("parameter required BOOL field exists")
        + header.len();
    invalid_bool[payload] = 2;
    assert_eq!(
        Snapshot::decode(&invalid_bool, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::InvalidValue
    );

    let mut invalid_spelling_offsets = help_fixture();
    let spelling_data = invalid_spelling_offsets
        .windows(b"--shout".len())
        .position(|window| window == b"--shout")
        .expect("parameter spelling vector data exists");
    invalid_spelling_offsets[spelling_data - 8..spelling_data].copy_from_slice(&8u64.to_le_bytes());
    assert_eq!(
        Snapshot::decode(&invalid_spelling_offsets, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::LengthMismatch
    );

    let mut invalid_hidden = help_fixture();
    let hidden_header = [11, 0, 8, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
    let hidden_payload = invalid_hidden
        .windows(hidden_header.len())
        .position(|window| window == hidden_header)
        .expect("parameter hidden BOOL field exists")
        + hidden_header.len();
    invalid_hidden[hidden_payload] = 2;
    assert_eq!(
        Snapshot::decode(&invalid_hidden, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::InvalidValue
    );
}

#[test]
fn help_target_must_identify_a_command_in_the_embedded_graph() {
    let mut bytes = help_fixture();
    let target = bytes.len() - 8;
    bytes[target..].copy_from_slice(&99u64.to_le_bytes());

    assert_eq!(
        Snapshot::decode(&bytes, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::InvalidIdentity
    );
}

#[test]
fn nested_command_record_requires_a_scalar_count() {
    let mut bytes = help_fixture();
    // Header (48), Help record header (16), then field 1 count at +4.
    bytes[68..72].copy_from_slice(&2u32.to_le_bytes());

    assert_eq!(
        Snapshot::decode(&bytes, SnapshotLimits::default())
            .unwrap_err()
            .code(),
        DecodeErrorCode::InvalidField
    );
}

#[test]
fn hidden_options_and_arguments_decode_but_never_render() {
    let bytes = hidden_help_fixture();
    let Snapshot::Help(help) = Snapshot::decode(&bytes, SnapshotLimits::default()).unwrap() else {
        panic!("hidden fixture decoded as another kind");
    };
    let parameters = help.target_parameters().collect::<Vec<_>>();
    assert_eq!(parameters.len(), 4);
    assert_eq!(
        parameters
            .iter()
            .map(|parameter| parameter.hidden)
            .collect::<Vec<_>>(),
        [false, true, false, true]
    );

    let rendered =
        render_snapshot(&bytes, SnapshotLimits::default(), RenderOptions::default()).unwrap();
    let plain = String::from_utf8(rendered.plain).unwrap();
    let ansi = String::from_utf8(rendered.ansi).unwrap();
    for public in [
        "--public",
        "PUBLIC_OPTION_HELP",
        "visible",
        "PUBLIC_ARGUMENT_HELP",
    ] {
        assert!(plain.contains(public));
    }
    for secret in [
        "--secret",
        "SECRET_OPTION_HELP",
        "token",
        "SECRET_ARGUMENT_HELP",
    ] {
        assert!(!plain.contains(secret));
        assert!(!ansi.contains(secret));
    }
}

#[test]
fn no_help_argument_and_repeated_section_epilog_are_preserved_without_duplication() {
    let bytes = repeated_heading_epilog_fixture();
    let Snapshot::Help(help) = Snapshot::decode(&bytes, SnapshotLimits::default()).unwrap() else {
        panic!("epilog fixture decoded as another kind");
    };
    let argument = help
        .target_parameters()
        .find(|parameter| parameter.kind == ParameterKind::Argument)
        .expect("live fixture contains its no-help argument");
    assert_eq!(argument.help, None);

    let rendered = render_snapshot(
        &bytes,
        SnapshotLimits::default(),
        RenderOptions {
            height: 48,
            ..RenderOptions::default()
        },
    )
    .unwrap();
    let plain = String::from_utf8(rendered.plain).unwrap();

    assert!(plain.contains("NAME · TEXT"));
    assert!(plain.contains("EPILOG_ARGUMENT_TEXT"));
    assert!(plain.contains("EPILOG_OPTION_TEXT"));
    assert_eq!(plain.matches("PUBLIC_OPTION_ROW").count(), 1);
    assert_eq!(plain.matches("EPILOG_ARGUMENT_TEXT").count(), 1);
    assert_eq!(plain.matches("EPILOG_OPTION_TEXT").count(), 1);
}

#[test]
fn renderer_source_has_no_ambient_console_or_process_inputs() {
    let source = concat!(
        include_str!("../src/decode.rs"),
        include_str!("../src/render.rs"),
    );
    for forbidden in [
        "std::env",
        "current_dir(",
        "from_terminal(",
        "Console::capture()",
        "atty::",
        "crossterm::terminal",
    ] {
        assert!(
            !source.contains(forbidden),
            "ambient route is forbidden: {forbidden}"
        );
    }
}

#[test]
fn tab_expansion_is_charged_at_the_exact_acceptance_boundary() {
    let mut bytes = help_fixture();
    let start = bytes
        .windows("Usage:".len())
        .position(|window| window == b"Usage:")
        .expect("canonical help contains Usage");
    let end = bytes.len() - 24; // Help target field header and U64 payload.
    for byte in &mut bytes[start..end] {
        if *byte != b'\n' {
            *byte = b'\t';
        }
    }

    let mut rejected = 1usize;
    let mut accepted = RenderOptions::default().max_output_bytes;
    while rejected + 1 < accepted {
        let candidate = rejected + (accepted - rejected) / 2;
        let options = RenderOptions {
            max_output_bytes: candidate,
            ..RenderOptions::default()
        };
        if render_snapshot(&bytes, SnapshotLimits::default(), options).is_ok() {
            accepted = candidate;
        } else {
            rejected = candidate;
        }
    }

    let rendered = render_snapshot(
        &bytes,
        SnapshotLimits::default(),
        RenderOptions {
            max_output_bytes: accepted,
            ..RenderOptions::default()
        },
    )
    .unwrap();
    let error = render_snapshot(
        &bytes,
        SnapshotLimits::default(),
        RenderOptions {
            max_output_bytes: accepted - 1,
            ..RenderOptions::default()
        },
    )
    .unwrap_err();

    assert!(rendered.plain.len() <= accepted);
    assert!(rendered.ansi.len() <= accepted);
    assert_eq!(error.code(), RenderFailureCode::LimitExceeded);
}

#[test]
fn ambient_debug_file_canary_is_not_touched() {
    if std::env::var_os(CANARY_CHILD).is_some() {
        let help = render_snapshot(
            &help_fixture(),
            SnapshotLimits::default(),
            RenderOptions::default(),
        )
        .unwrap();
        let error = render_snapshot(
            &error_fixture(),
            SnapshotLimits::default(),
            RenderOptions::default(),
        )
        .unwrap();
        println!(
            "CANARY:{:016x}",
            stable_hash(&[help.plain, help.ansi, error.plain, error.ansi])
        );
        return;
    }

    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!(
        "rich-click-snapshot-canary-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();

    let dumb_segments = directory.join("dumb-segments.log");
    let dumb_ansi = directory.join("dumb-ansi.log");
    let color_segments = directory.join("color-segments.log");
    let color_ansi = directory.join("color-ansi.log");
    let dumb_hash = run_canary_child("dumb", &dumb_segments, &dumb_ansi);
    let color_hash = run_canary_child("xterm-256color", &color_segments, &color_ansi);

    assert_eq!(dumb_hash, color_hash);
    for path in [&dumb_segments, &dumb_ansi, &color_segments, &color_ansi] {
        assert!(
            !path.exists(),
            "ambient Rich debug file was created: {path:?}"
        );
    }
    std::fs::remove_dir(directory).unwrap();
}

fn run_canary_child(
    term: &str,
    segments_path: &std::path::Path,
    ansi_path: &std::path::Path,
) -> String {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg("ambient_debug_file_canary_is_not_touched")
        .arg("--nocapture")
        .env(CANARY_CHILD, "1")
        .env("TERM", term)
        .env("RICH_RS_DEBUG_SEGMENTS_FILTER", "")
        .env("RICH_RS_DEBUG_SEGMENTS_FILE", segments_path)
        .env("RICH_RS_DEBUG_ANSI_FILE", ansi_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "canary child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .find(|line| line.starts_with("CANARY:"))
        .expect("child emitted a canary hash")
        .to_owned()
}

fn stable_hash(buffers: &[Vec<u8>]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in buffers.iter().flat_map(|buffer| buffer.iter()) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
