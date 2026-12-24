use std::mem::{align_of, size_of};
use std::ptr;
use std::sync::Arc;

use rich_click_ffi::*;

fn fixture(source: &str) -> Vec<u8> {
    let source = source.trim();
    source
        .as_bytes()
        .chunks_exact(2)
        .map(|digits| u8::from_str_radix(std::str::from_utf8(digits).unwrap(), 16).unwrap())
        .collect()
}

fn help_fixture() -> Vec<u8> {
    fixture(include_str!(
        "../../snapshot-renderer/tests/fixtures/canonical_help.hex"
    ))
}

fn error_fixture() -> Vec<u8> {
    fixture(include_str!(
        "../../snapshot-renderer/tests/fixtures/canonical_error.hex"
    ))
}

unsafe fn config_with(mut update: impl FnMut(&mut RichClickConfigInput)) -> *mut RichClickConfig {
    let mut input = RichClickConfigInput::default();
    update(&mut input);
    let mut builder = ptr::null_mut();
    assert_eq!(
        unsafe { rich_click_config_builder_new(&mut builder) },
        RICH_CLICK_OK
    );
    assert_eq!(
        unsafe { rich_click_config_builder_apply(builder, &input) },
        RICH_CLICK_OK
    );
    let mut config = ptr::null_mut();
    assert_eq!(
        unsafe { rich_click_config_builder_finish(&mut builder, &mut config) },
        RICH_CLICK_OK
    );
    assert!(builder.is_null());
    config
}

unsafe fn render(
    bytes: &[u8],
    config: *const RichClickConfig,
    help: bool,
) -> (
    RichClickResult,
    RichClickBuffer,
    RichClickRenderReceipt,
    RichClickFailure,
) {
    let snapshot = RichClickBytes {
        data: bytes.as_ptr(),
        len: bytes.len() as u64,
    };
    let mut output = RichClickBuffer::default();
    let mut receipt = RichClickRenderReceipt::default();
    let mut failure = RichClickFailure::default();
    let result = if help {
        unsafe { rich_click_render_help(snapshot, config, &mut output, &mut receipt, &mut failure) }
    } else {
        unsafe {
            rich_click_render_error(snapshot, config, &mut output, &mut receipt, &mut failure)
        }
    };
    (result, output, receipt, failure)
}

#[test]
fn metadata_and_layout_are_exact() {
    let mut version = RichClickAbiVersion::default();
    let mut layout = RichClickAbiLayout::default();
    assert_eq!(
        unsafe { rich_click_abi_version(&mut version) },
        RICH_CLICK_OK
    );
    assert_eq!(unsafe { rich_click_abi_layout(&mut layout) }, RICH_CLICK_OK);
    assert_eq!(version.abi_major, 0);
    assert_eq!(version.abi_minor, 1);
    assert_eq!(version.snapshot_major, 1);
    assert_ne!(version.feature_flags & RICH_CLICK_FEATURE_RENDER_HELP, 0);
    assert_ne!(version.feature_flags & RICH_CLICK_FEATURE_RENDER_ERROR, 0);
    assert_eq!(layout.struct_size as usize, size_of::<RichClickAbiLayout>());
    assert_eq!(
        layout.struct_align as usize,
        align_of::<RichClickAbiLayout>()
    );
    assert_eq!(layout.buffer_size as usize, size_of::<RichClickBuffer>());
    assert_eq!(layout.failure_size as usize, size_of::<RichClickFailure>());
    assert_eq!(
        layout.receipt_size as usize,
        size_of::<RichClickRenderReceipt>()
    );
    assert_eq!(
        layout.config_input_size as usize,
        size_of::<RichClickConfigInput>()
    );
    assert_eq!(layout.reserved, [0; 4]);
}

#[test]
fn plain_and_ansi_help_are_owned_deterministic_and_receipted() {
    let bytes = help_fixture();
    unsafe {
        let mut plain_config = config_with(|_| {});
        let (result, mut plain, receipt, mut failure) = render(&bytes, plain_config, true);
        assert_eq!(result, RICH_CLICK_OK);
        assert_eq!(receipt.operation, RICH_CLICK_OPERATION_HELP);
        assert_eq!(receipt.output_mode, RICH_CLICK_OUTPUT_PLAIN);
        assert_eq!(receipt.output_len, plain.len);
        assert_ne!(receipt.input_sha256, [0; 32]);
        let plain_bytes = std::slice::from_raw_parts(plain.data, plain.len as usize).to_vec();
        assert!(String::from_utf8_lossy(&plain_bytes).contains("--shout"));
        assert!(!plain_bytes.contains(&0x1b));
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_buffer_destroy(&mut plain), RICH_CLICK_OK);
        assert_eq!(rich_click_buffer_destroy(&mut plain), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut plain_config), RICH_CLICK_OK);

        let mut ansi_config = config_with(|input| {
            input.output_mode = RICH_CLICK_OUTPUT_ANSI;
            input.ansi_color = RICH_CLICK_ANSI_TRUE_COLOR;
        });
        let (result, mut ansi, receipt, mut failure) = render(&bytes, ansi_config, true);
        assert_eq!(result, RICH_CLICK_OK);
        assert_eq!(receipt.output_mode, RICH_CLICK_OUTPUT_ANSI);
        let ansi_bytes = std::slice::from_raw_parts(ansi.data, ansi.len as usize);
        assert!(ansi_bytes.windows(2).any(|window| window == b"\x1b["));
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_buffer_destroy(&mut ansi), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut ansi_config), RICH_CLICK_OK);
    }
}

#[test]
fn error_rendering_and_operation_mismatch_are_structured() {
    unsafe {
        let mut config = config_with(|input| input.width = 72);
        let (result, mut output, receipt, mut failure) = render(&error_fixture(), config, false);
        assert_eq!(result, RICH_CLICK_OK);
        assert_eq!(receipt.operation, RICH_CLICK_OPERATION_ERROR);
        let output_bytes = std::slice::from_raw_parts(output.data, output.len as usize);
        assert!(String::from_utf8_lossy(output_bytes).contains("Missing argument NAME"));
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);

        let (result, mut output, receipt, mut failure) = render(&error_fixture(), config, true);
        assert_eq!(result, RICH_CLICK_ERROR_SNAPSHOT);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_SNAPSHOT);
        assert!(!failure.diagnostic.data.is_null());
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn malformed_snapshot_control_injection_and_limits_fail_transactionally() {
    unsafe {
        let mut config = config_with(|_| {});
        for malformed in [Vec::new(), vec![0xff], help_fixture()[..40].to_vec()] {
            let (result, mut output, receipt, mut failure) = render(&malformed, config, true);
            assert_eq!(result, RICH_CLICK_ERROR_SNAPSHOT);
            assert!(output.data.is_null());
            assert_eq!(receipt, RichClickRenderReceipt::default());
            assert_eq!(failure.domain, RICH_CLICK_FAILURE_SNAPSHOT);
            assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
            assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        }

        let mut injected = help_fixture();
        let offset = injected
            .windows(b"Usage:".len())
            .position(|window| window == b"Usage:")
            .unwrap();
        injected[offset] = 0x1b;
        let (result, mut output, receipt, mut failure) = render(&injected, config, true);
        assert_eq!(result, RICH_CLICK_ERROR_RENDER);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_RENDER);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);

        let mut tiny = config_with(|input| input.max_total_bytes = 48);
        let (result, mut output, receipt, mut failure) = render(&help_fixture(), tiny, true);
        assert_eq!(result, RICH_CLICK_ERROR_LIMIT_EXCEEDED);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut tiny), RICH_CLICK_OK);
    }
}

#[test]
fn config_validation_rejects_unsupported_and_reserved_fields_without_mutation() {
    unsafe {
        let mut builder = ptr::null_mut();
        assert_eq!(rich_click_config_builder_new(&mut builder), RICH_CLICK_OK);
        let unsupported = RichClickConfigInput {
            theme: 2,
            ..RichClickConfigInput::default()
        };
        assert_eq!(
            rich_click_config_builder_apply(builder, &unsupported),
            RICH_CLICK_ERROR_UNSUPPORTED
        );
        let mut reserved = RichClickConfigInput::default();
        reserved.reserved[3] = 1;
        assert_eq!(
            rich_click_config_builder_apply(builder, &reserved),
            RICH_CLICK_ERROR_INVALID_ARGUMENT
        );
        let invalid_limit = RichClickConfigInput {
            max_record_depth: 0,
            ..RichClickConfigInput::default()
        };
        assert_eq!(
            rich_click_config_builder_apply(builder, &invalid_limit),
            RICH_CLICK_ERROR_LIMIT_EXCEEDED
        );
        let mut config = ptr::null_mut();
        assert_eq!(
            rich_click_config_builder_finish(&mut builder, &mut config),
            RICH_CLICK_OK
        );
        let (result, mut output, _, mut failure) = render(&help_fixture(), config, true);
        assert_eq!(
            result, RICH_CLICK_OK,
            "failed apply must preserve builder defaults"
        );
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn borrowed_snapshot_is_copied_and_config_supports_concurrent_renders() {
    let original = help_fixture();
    unsafe {
        let mut config = config_with(|_| {});
        let shared = Arc::new(original.clone());
        let config_address = config as usize;
        let threads = (0..8)
            .map(|_| {
                let bytes = Arc::clone(&shared);
                std::thread::spawn(move || {
                    let (result, mut output, receipt, mut failure) =
                        render(&bytes, config_address as *const RichClickConfig, true);
                    assert_eq!(result, RICH_CLICK_OK);
                    let owned =
                        std::slice::from_raw_parts(output.data, output.len as usize).to_vec();
                    assert_eq!(receipt.output_len, owned.len() as u64);
                    assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
                    assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
                    owned
                })
            })
            .collect::<Vec<_>>();
        let outputs = threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect::<Vec<_>>();
        assert!(outputs.windows(2).all(|pair| pair[0] == pair[1]));

        let mut mutable = original;
        let (result, mut output, _, mut failure) = render(&mutable, config, true);
        assert_eq!(result, RICH_CLICK_OK);
        let copied_output = std::slice::from_raw_parts(output.data, output.len as usize).to_vec();
        mutable.fill(0);
        assert!(String::from_utf8_lossy(&copied_output).contains("bindings-core"));
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn malformed_buffer_receipt_never_frees_or_neutralizes_the_live_owner() {
    unsafe {
        let mut config = config_with(|_| {});
        let (result, mut output, _, mut failure) = render(&help_fixture(), config, true);
        assert_eq!(result, RICH_CLICK_OK);
        let receipt = output.receipt;
        output.receipt ^= u64::MAX;
        assert_eq!(
            rich_click_buffer_destroy(&mut output),
            RICH_CLICK_ERROR_INVALID_STATE
        );
        assert!(!output.data.is_null());
        output.receipt = receipt;
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn selected_plain_output_budget_ignores_larger_unselected_ansi_bytes() {
    unsafe {
        let mut plain = config_with(|input| {
            input.output_mode = RICH_CLICK_OUTPUT_PLAIN;
            input.max_output_bytes = 3_500;
        });
        let (result, mut output, receipt, mut failure) = render(&help_fixture(), plain, true);
        assert_eq!(result, RICH_CLICK_OK);
        assert!(output.len <= 3_500);
        assert_eq!(receipt.output_len, output.len);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut plain), RICH_CLICK_OK);

        let mut ansi = config_with(|input| {
            input.output_mode = RICH_CLICK_OUTPUT_ANSI;
            input.max_output_bytes = 3_500;
        });
        let (result, mut output, receipt, mut failure) = render(&help_fixture(), ansi, true);
        assert_eq!(result, RICH_CLICK_ERROR_LIMIT_EXCEEDED);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_RENDER);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut ansi), RICH_CLICK_OK);
    }
}

#[test]
fn copied_buffer_and_failure_receipts_cannot_double_destroy() {
    unsafe {
        let mut config = config_with(|_| {});
        let (result, mut output, _, mut failure) = render(&error_fixture(), config, true);
        assert_eq!(result, RICH_CLICK_ERROR_SNAPSHOT);
        let valid_size = failure.struct_size;
        failure.struct_size = 0;
        assert_eq!(
            rich_click_failure_destroy(&mut failure),
            RICH_CLICK_ERROR_INVALID_STATE
        );
        failure.struct_size = valid_size;
        let mut failure_alias = std::ptr::read(&failure);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(
            rich_click_failure_destroy(&mut failure_alias),
            RICH_CLICK_ERROR_INVALID_STATE
        );

        let (result, mut output2, _, mut neutral_failure) = render(&help_fixture(), config, true);
        assert_eq!(result, RICH_CLICK_OK);
        let mut output_alias = output2;
        assert_eq!(rich_click_buffer_destroy(&mut output2), RICH_CLICK_OK);
        assert_eq!(
            rich_click_buffer_destroy(&mut output_alias),
            RICH_CLICK_ERROR_INVALID_STATE
        );
        assert_eq!(
            rich_click_failure_destroy(&mut neutral_failure),
            RICH_CLICK_OK
        );
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn unsupported_snapshot_version_and_feature_have_distinct_results() {
    unsafe {
        let mut config = config_with(|_| {});
        let mut version = help_fixture();
        version[12..14].copy_from_slice(&1u16.to_le_bytes());
        let (result, mut output, receipt, mut failure) = render(&version, config, true);
        assert_eq!(result, RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_VERSION);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_SNAPSHOT);
        assert_eq!(failure.has_snapshot_offset, 1);
        assert_eq!(failure.snapshot_offset, 10);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);

        let mut feature = help_fixture();
        feature[16..20].copy_from_slice(&1u32.to_le_bytes());
        feature[14..16].copy_from_slice(&99u16.to_le_bytes());
        feature[24..32].copy_from_slice(&0u64.to_le_bytes());
        let (result, mut output, receipt, mut failure) = render(&feature, config, true);
        assert_eq!(result, RICH_CLICK_ERROR_UNSUPPORTED_SNAPSHOT_FEATURE);
        assert!(output.data.is_null());
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_SNAPSHOT);
        assert_eq!(failure.has_snapshot_offset, 1);
        assert_eq!(failure.snapshot_offset, 16);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn oversized_nonnull_snapshot_is_a_limit_failure_not_a_null_failure() {
    unsafe {
        let mut config = config_with(|_| {});
        let snapshot = RichClickBytes {
            data: ptr::dangling::<u8>(),
            len: RICH_CLICK_MAX_BORROWED_BYTES + 1,
        };
        let mut output = RichClickBuffer::default();
        let mut receipt = RichClickRenderReceipt::default();
        let mut failure = RichClickFailure::default();
        let result =
            rich_click_render_help(snapshot, config, &mut output, &mut receipt, &mut failure);
        assert_eq!(result, RICH_CLICK_ERROR_LIMIT_EXCEEDED);
        assert_eq!(failure.domain, RICH_CLICK_FAILURE_ARGUMENT);
        assert_eq!(failure.detail_code, 5);
        assert_eq!(receipt, RichClickRenderReceipt::default());
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn failure_destroy_rejects_invalid_domain_and_offset_state_before_freeing() {
    unsafe {
        let mut config = config_with(|_| {});
        let (result, mut output, _, mut failure) = render(&error_fixture(), config, true);
        assert_eq!(result, RICH_CLICK_ERROR_SNAPSHOT);
        let receipt = failure.diagnostic.receipt;

        failure.domain = 99;
        assert_eq!(
            rich_click_failure_destroy(&mut failure),
            RICH_CLICK_ERROR_INVALID_STATE
        );
        assert_eq!(failure.diagnostic.receipt, receipt);
        failure.domain = RICH_CLICK_FAILURE_SNAPSHOT;

        failure.has_snapshot_offset = 0;
        failure.snapshot_offset = 7;
        assert_eq!(
            rich_click_failure_destroy(&mut failure),
            RICH_CLICK_ERROR_INVALID_STATE
        );
        assert_eq!(failure.diagnostic.receipt, receipt);
        failure.snapshot_offset = 0;
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn snapshot_and_config_storage_cannot_alias_render_outputs() {
    unsafe {
        let mut config = config_with(|_| {});
        let mut output = RichClickBuffer::default();
        let snapshot = RichClickBytes {
            data: (&output as *const RichClickBuffer).cast(),
            len: size_of::<RichClickBuffer>() as u64,
        };
        let mut receipt = RichClickRenderReceipt::default();
        let mut failure = RichClickFailure::default();
        assert_eq!(
            rich_click_render_help(snapshot, config, &mut output, &mut receipt, &mut failure,),
            RICH_CLICK_ERROR_INVALID_ARGUMENT
        );
        assert!(output.data.is_null());

        let sentinel = RichClickBuffer {
            data: ptr::dangling_mut::<u8>(),
            len: 17,
            receipt: 23,
        };
        output = sentinel;
        let oversized_overlap = RichClickBytes {
            data: (&output as *const RichClickBuffer).cast(),
            len: RICH_CLICK_MAX_BORROWED_BYTES + 1,
        };
        assert_eq!(
            rich_click_render_help(
                oversized_overlap,
                config,
                &mut output,
                &mut receipt,
                &mut failure,
            ),
            RICH_CLICK_ERROR_INVALID_ARGUMENT
        );
        assert_eq!(output.data, sentinel.data);
        assert_eq!(output.len, sentinel.len);
        assert_eq!(output.receipt, sentinel.receipt);

        let valid_snapshot = help_fixture();
        assert_eq!(
            rich_click_render_help(
                RichClickBytes {
                    data: valid_snapshot.as_ptr(),
                    len: valid_snapshot.len() as u64,
                },
                config,
                &mut output,
                config.cast::<RichClickRenderReceipt>(),
                &mut failure,
            ),
            RICH_CLICK_ERROR_INVALID_ARGUMENT
        );
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[test]
fn decodes_and_renders_live_click_rs_extended_snapshots() {
    use click::{
        Argument, Command, Group, InvocationRequest, SnapshotArtifact,
        SnapshotLimits as ClickLimits, invoke_structured,
    };

    let greet = Command::new("greet")
        .help("Greet a person.")
        .short_help("Greet someone.")
        .options_metavar("[FLAGS]")
        .add_help_option(true)
        .argument(
            Argument::new("name")
                .required(true)
                .help("Who to greet.")
                .build(),
        )
        .build();
    let root = Group::new("demo")
        .help("Demo CLI.")
        .short_help("Demo root.")
        .command(greet)
        .build();

    let cmd_artifact = SnapshotArtifact::from_command(&root, ClickLimits::default()).unwrap();
    let decoded_cmd = rich_click_snapshot_renderer::Snapshot::decode(
        cmd_artifact.as_bytes(),
        rich_click_snapshot_renderer::SnapshotLimits::default(),
    )
    .expect("live click-rs command snapshot must decode");
    assert!(matches!(
        decoded_cmd,
        rich_click_snapshot_renderer::Snapshot::Command(_)
    ));

    let mut config = unsafe { config_with(|_| {}) };
    for args in [
        vec!["--help".to_owned()],
        vec!["greet".to_owned(), "--help".to_owned()],
    ] {
        let mut result = invoke_structured(&root, InvocationRequest::new("demo", args));
        let artifact =
            SnapshotArtifact::from_invocation(&root, &mut result, ClickLimits::default())
                .expect("from_invocation should succeed")
                .expect("help should yield an artifact");
        let (rc, mut out, _receipt, mut failure) =
            unsafe { render(artifact.artifact.as_bytes(), config, true) };
        if rc != RICH_CLICK_OK {
            let msg = if failure.diagnostic.data.is_null() {
                String::new()
            } else {
                String::from_utf8_lossy(unsafe {
                    std::slice::from_raw_parts(
                        failure.diagnostic.data,
                        failure.diagnostic.len as usize,
                    )
                })
                .into_owned()
            };
            panic!("render_help failed with {:?}: {}", rc, msg);
        }
        assert!(out.len > 0);
        unsafe {
            assert_eq!(rich_click_buffer_destroy(&mut out), RICH_CLICK_OK);
            assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        }
    }

    let mut err_result = invoke_structured(
        &root,
        InvocationRequest::new("demo", vec!["greet".to_owned()]),
    );
    let err_artifact =
        SnapshotArtifact::from_invocation(&root, &mut err_result, ClickLimits::default())
            .expect("from_invocation error should succeed")
            .expect("error should yield an artifact");
    let (rc, mut out, _receipt, mut failure) =
        unsafe { render(err_artifact.artifact.as_bytes(), config, false) };
    assert_eq!(rc, RICH_CLICK_OK);
    assert!(out.len > 0);
    unsafe {
        assert_eq!(rich_click_buffer_destroy(&mut out), RICH_CLICK_OK);
        assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}

#[cfg(feature = "fault-injection")]
#[test]
fn forced_panic_is_contained() {
    assert_eq!(
        unsafe { rich_click_test_force_panic() },
        RICH_CLICK_ERROR_PANIC
    );
}

#[cfg(feature = "fault-injection")]
#[test]
fn render_stage_panics_leave_atomic_outputs_and_structured_failure() {
    unsafe {
        let mut config = config_with(|_| {});
        for stage in 1..=3 {
            assert_eq!(rich_click_test_set_fault(stage), RICH_CLICK_OK);
            let (result, mut output, receipt, mut failure) = render(&help_fixture(), config, true);
            assert_eq!(result, RICH_CLICK_ERROR_PANIC);
            assert!(output.data.is_null());
            assert_eq!(receipt, RichClickRenderReceipt::default());
            assert_eq!(failure.domain, RICH_CLICK_FAILURE_PANIC);
            assert_eq!(rich_click_buffer_destroy(&mut output), RICH_CLICK_OK);
            assert_eq!(rich_click_failure_destroy(&mut failure), RICH_CLICK_OK);
        }
        assert_eq!(rich_click_test_set_fault(0), RICH_CLICK_OK);
        assert_eq!(rich_click_config_destroy(&mut config), RICH_CLICK_OK);
    }
}
