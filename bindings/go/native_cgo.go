//go:build cgo

package richclick

/*
#cgo linux LDFLAGS: -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
#include <stddef.h>
#include <stdint.h>
#include <rich_click.h>

typedef struct { RichClickResult result; RichClickAbiVersion value; } GoRichVersionReceipt;
typedef struct { RichClickResult result; RichClickAbiLayout value; } GoRichLayoutReceipt;
typedef struct { RichClickResult result; RichClickConfigInput value; } GoRichInputReceipt;
typedef struct { RichClickResult result; void *pointer; } GoRichOwnerReceipt;
typedef struct { RichClickResult result; void *remaining; void *finished; } GoRichFinishReceipt;
typedef struct {
    RichClickResult result;
    RichClickBuffer output;
    RichClickRenderReceipt receipt;
    RichClickFailure failure;
} GoRichRenderReceipt;

static GoRichVersionReceipt go_rich_version(void) {
    GoRichVersionReceipt r = {0}; r.result = rich_click_abi_version(&r.value); return r;
}
static GoRichLayoutReceipt go_rich_layout(void) {
    GoRichLayoutReceipt r = {0}; r.result = rich_click_abi_layout(&r.value); return r;
}
static GoRichInputReceipt go_rich_default_input(void) {
    GoRichInputReceipt r = {0}; r.result = rich_click_config_input_default(&r.value); return r;
}
static GoRichOwnerReceipt go_rich_builder_new(void) {
    RichClickConfigBuilder *p = NULL; RichClickResult code = rich_click_config_builder_new(&p);
    GoRichOwnerReceipt r = {code, p}; return r;
}
static GoRichFinishReceipt go_rich_builder_finish(void *p) {
    RichClickConfigBuilder *remaining = (RichClickConfigBuilder *)p; RichClickConfig *finished = NULL;
    RichClickResult code = rich_click_config_builder_finish(&remaining, &finished);
    GoRichFinishReceipt r = {code, remaining, finished}; return r;
}
static RichClickResult go_rich_builder_destroy(void *p) { RichClickConfigBuilder *v = p; return rich_click_config_builder_destroy(&v); }
static RichClickResult go_rich_config_destroy(void *p) { RichClickConfig *v = p; return rich_click_config_destroy(&v); }
static RichClickResult go_rich_builder_apply(void *p, RichClickConfigInput input) {
    return rich_click_config_builder_apply((RichClickConfigBuilder *)p, &input);
}
static GoRichRenderReceipt go_rich_render(uint32_t operation, const uint8_t *data, uint64_t len, const void *config) {
    GoRichRenderReceipt r = {0}; RichClickBytes bytes = {data, len};
    if (operation == RICH_CLICK_OPERATION_HELP) {
        r.result = rich_click_render_help(bytes, (const RichClickConfig *)config, &r.output, &r.receipt, &r.failure);
    } else {
        r.result = rich_click_render_error(bytes, (const RichClickConfig *)config, &r.output, &r.receipt, &r.failure);
    }
    return r;
}
static RichClickResult go_rich_buffer_destroy(RichClickBuffer *p) { return rich_click_buffer_destroy(p); }
static RichClickResult go_rich_failure_destroy(RichClickFailure *p) { return rich_click_failure_destroy(p); }

static size_t go_rich_offset_bytes_data(void) { return offsetof(RichClickBytes, data); }
static size_t go_rich_offset_bytes_len(void) { return offsetof(RichClickBytes, len); }
static size_t go_rich_offset_buffer_data(void) { return offsetof(RichClickBuffer, data); }
static size_t go_rich_offset_buffer_len(void) { return offsetof(RichClickBuffer, len); }
static size_t go_rich_offset_buffer_receipt(void) { return offsetof(RichClickBuffer, receipt); }
static size_t go_rich_offset_failure_domain(void) { return offsetof(RichClickFailure, domain); }
static size_t go_rich_offset_failure_detail(void) { return offsetof(RichClickFailure, detail_code); }
static size_t go_rich_offset_failure_snapshot_offset(void) { return offsetof(RichClickFailure, snapshot_offset); }
static size_t go_rich_offset_failure_field_path(void) { return offsetof(RichClickFailure, field_path); }
static size_t go_rich_offset_failure_diagnostic(void) { return offsetof(RichClickFailure, diagnostic); }
static size_t go_rich_offset_receipt_hash(void) { return offsetof(RichClickRenderReceipt, input_sha256); }
static size_t go_rich_offset_receipt_output_len(void) { return offsetof(RichClickRenderReceipt, output_len); }
static size_t go_rich_offset_input_max_output(void) { return offsetof(RichClickConfigInput, max_output_bytes); }
static size_t go_rich_align_layout(void) { return _Alignof(RichClickAbiLayout); }
static size_t go_rich_align_result(void) { return _Alignof(RichClickResult); }
static size_t go_rich_align_version(void) { return _Alignof(RichClickAbiVersion); }
static size_t go_rich_align_bytes(void) { return _Alignof(RichClickBytes); }
static size_t go_rich_align_buffer(void) { return _Alignof(RichClickBuffer); }
static size_t go_rich_align_failure(void) { return _Alignof(RichClickFailure); }
static size_t go_rich_align_receipt(void) { return _Alignof(RichClickRenderReceipt); }
static size_t go_rich_align_input(void) { return _Alignof(RichClickConfigInput); }
static uint8_t go_rich_test_malformed_receipts(void) {
    RichClickBuffer bad = {(uint8_t *)(uintptr_t)1, 1, UINT64_MAX};
    if (rich_click_buffer_destroy(&bad) != RICH_CLICK_ERROR_INVALID_STATE ||
        bad.data != (uint8_t *)(uintptr_t)1 || bad.len != 1 || bad.receipt != UINT64_MAX) return 0;
    RichClickFailure failure = {0};
    failure.struct_size = sizeof(RichClickFailure);
    failure.domain = RICH_CLICK_FAILURE_NONE;
    failure.field_path = bad;
    if (rich_click_failure_destroy(&failure) != RICH_CLICK_ERROR_INVALID_STATE ||
        failure.field_path.receipt != UINT64_MAX) return 0;
    return 1;
}
*/
import "C"

import (
	"crypto/sha256"
	"errors"
	"fmt"
	"math"
	"runtime"
	"sync"
	"unsafe"
)

const expectedHeaderSHA256 = "6cfea6363c1295aa33a5fce4c1192262ccde231b9e0e82d9f4c28f3538bc9207"

var abiOnce sync.Once
var abiErr error

// EnsureABI validates version, features, complete structure layouts, and offsets.
func EnsureABI() error {
	abiOnce.Do(func() { abiErr = ensureABI() })
	return abiErr
}

func ensureABI() error {
	v := C.go_rich_version()
	if err := resultError(uint32(v.result)); err != nil {
		return err
	}
	if v.value.abi_major != C.RICH_CLICK_ABI_MAJOR || v.value.abi_minor != C.RICH_CLICK_ABI_MINOR ||
		v.value.snapshot_major != C.RICH_CLICK_SNAPSHOT_MAJOR || v.value.snapshot_minor != C.RICH_CLICK_SNAPSHOT_MINOR {
		return ErrABIMismatch
	}
	const features = uint64(C.RICH_CLICK_FEATURE_OWNED_BUFFERS | C.RICH_CLICK_FEATURE_CONFIG_BUILDER |
		C.RICH_CLICK_FEATURE_RENDER_HELP | C.RICH_CLICK_FEATURE_RENDER_ERROR | C.RICH_CLICK_FEATURE_PLAIN_OUTPUT |
		C.RICH_CLICK_FEATURE_ANSI_OUTPUT | C.RICH_CLICK_FEATURE_STRUCTURED_FAILURES |
		C.RICH_CLICK_FEATURE_CONCURRENT_CONFIG | C.RICH_CLICK_FEATURE_SEMANTIC_PARAMETER_TABLES)
	if uint64(v.value.feature_flags) != features {
		return ErrABIMismatch
	}
	l := C.go_rich_layout()
	if err := resultError(uint32(l.result)); err != nil {
		return err
	}
	checks := [][2]uint64{
		{uint64(l.value.struct_size), C.sizeof_RichClickAbiLayout}, {uint64(l.value.struct_align), uint64(C.go_rich_align_layout())},
		{uint64(l.value.result_size), C.sizeof_RichClickResult}, {uint64(l.value.result_align), uint64(C.go_rich_align_result())},
		{uint64(l.value.abi_version_size), C.sizeof_RichClickAbiVersion}, {uint64(l.value.abi_version_align), uint64(C.go_rich_align_version())},
		{uint64(l.value.bytes_size), C.sizeof_RichClickBytes}, {uint64(l.value.bytes_align), uint64(C.go_rich_align_bytes())},
		{uint64(l.value.buffer_size), C.sizeof_RichClickBuffer}, {uint64(l.value.buffer_align), uint64(C.go_rich_align_buffer())},
		{uint64(l.value.failure_size), C.sizeof_RichClickFailure}, {uint64(l.value.failure_align), uint64(C.go_rich_align_failure())},
		{uint64(l.value.receipt_size), C.sizeof_RichClickRenderReceipt}, {uint64(l.value.receipt_align), uint64(C.go_rich_align_receipt())},
		{uint64(l.value.config_input_size), C.sizeof_RichClickConfigInput}, {uint64(l.value.config_input_align), uint64(C.go_rich_align_input())},
		{uint64(l.value.bytes_data_offset), uint64(C.go_rich_offset_bytes_data())}, {uint64(l.value.bytes_len_offset), uint64(C.go_rich_offset_bytes_len())},
		{uint64(l.value.buffer_data_offset), uint64(C.go_rich_offset_buffer_data())}, {uint64(l.value.buffer_len_offset), uint64(C.go_rich_offset_buffer_len())},
		{uint64(l.value.buffer_receipt_offset), uint64(C.go_rich_offset_buffer_receipt())}, {uint64(l.value.failure_domain_offset), uint64(C.go_rich_offset_failure_domain())},
		{uint64(l.value.failure_detail_code_offset), uint64(C.go_rich_offset_failure_detail())}, {uint64(l.value.failure_snapshot_offset_offset), uint64(C.go_rich_offset_failure_snapshot_offset())},
		{uint64(l.value.failure_field_path_offset), uint64(C.go_rich_offset_failure_field_path())}, {uint64(l.value.failure_diagnostic_offset), uint64(C.go_rich_offset_failure_diagnostic())},
		{uint64(l.value.receipt_input_sha256_offset), uint64(C.go_rich_offset_receipt_hash())}, {uint64(l.value.receipt_output_len_offset), uint64(C.go_rich_offset_receipt_output_len())},
		{uint64(l.value.config_input_max_output_bytes_offset), uint64(C.go_rich_offset_input_max_output())},
	}
	for _, check := range checks {
		if check[0] != check[1] {
			return ErrABIMismatch
		}
	}
	for _, reserved := range l.value.reserved {
		if reserved != 0 {
			return ErrABIMismatch
		}
	}
	return nil
}

func cInputFromConfig(c Config) C.RichClickConfigInput {
	return C.RichClickConfigInput{struct_size: C.uint32_t(C.sizeof_RichClickConfigInput), width: C.uint32_t(c.Width), height: C.uint32_t(c.Height),
		output_mode: C.uint32_t(c.OutputMode), ansi_color: C.uint32_t(c.ANSIColor), theme: C.RICH_CLICK_THEME_RENDERER_DEFAULT,
		max_output_bytes: C.uint64_t(c.Limits.MaxOutputBytes), max_total_bytes: C.uint64_t(c.Limits.MaxTotalBytes),
		max_records: C.uint64_t(c.Limits.MaxRecords), max_fields_per_record: C.uint64_t(c.Limits.MaxFieldsPerRecord),
		max_vector_elements: C.uint64_t(c.Limits.MaxVectorElements), max_string_bytes: C.uint64_t(c.Limits.MaxStringBytes),
		max_record_depth: C.uint64_t(c.Limits.MaxRecordDepth)}
}

func nativeDefaultConfig() (Config, error) {
	if err := EnsureABI(); err != nil {
		return Config{}, err
	}
	r := C.go_rich_default_input()
	if err := resultError(uint32(r.result)); err != nil {
		return Config{}, err
	}
	i := r.value
	for _, v := range i.reserved_u32 {
		if v != 0 {
			return Config{}, ErrABIMismatch
		}
	}
	for _, v := range i.reserved {
		if v != 0 {
			return Config{}, ErrABIMismatch
		}
	}
	if i.struct_size != C.sizeof_RichClickConfigInput || i.theme != C.RICH_CLICK_THEME_RENDERER_DEFAULT {
		return Config{}, ErrABIMismatch
	}
	return Config{Width: uint32(i.width), Height: uint32(i.height), OutputMode: OutputMode(i.output_mode), ANSIColor: ANSIColor(i.ansi_color), Limits: Limits{
		MaxOutputBytes: uint64(i.max_output_bytes), MaxTotalBytes: uint64(i.max_total_bytes), MaxRecords: uint64(i.max_records),
		MaxFieldsPerRecord: uint64(i.max_fields_per_record), MaxVectorElements: uint64(i.max_vector_elements),
		MaxStringBytes: uint64(i.max_string_bytes), MaxRecordDepth: uint64(i.max_record_depth)}}, nil
}

func nativeNewConfig(input C.RichClickConfigInput) (unsafe.Pointer, error) {
	r := C.go_rich_builder_new()
	if err := resultError(uint32(r.result)); err != nil {
		return nil, err
	}
	p := r.pointer
	if p == nil {
		return nil, ErrABIMismatch
	}
	if err := resultError(uint32(C.go_rich_builder_apply(p, input))); err != nil {
		if destroyErr := resultError(uint32(C.go_rich_builder_destroy(p))); destroyErr != nil {
			return nil, ErrABIMismatch
		}
		return nil, err
	}
	f := C.go_rich_builder_finish(p)
	if f.remaining != nil {
		if destroyErr := resultError(uint32(C.go_rich_builder_destroy(f.remaining))); destroyErr != nil {
			return nil, ErrABIMismatch
		}
	}
	if err := resultError(uint32(f.result)); err != nil {
		if f.finished != nil {
			if destroyErr := resultError(uint32(C.go_rich_config_destroy(f.finished))); destroyErr != nil {
				return nil, ErrABIMismatch
			}
		}
		return nil, err
	}
	if f.remaining != nil || f.finished == nil {
		if f.finished != nil {
			if destroyErr := resultError(uint32(C.go_rich_config_destroy(f.finished))); destroyErr != nil {
				return nil, ErrABIMismatch
			}
		}
		return nil, ErrABIMismatch
	}
	return f.finished, nil
}

func nativeDestroyConfig(pointer unsafe.Pointer) error {
	err := resultError(uint32(C.go_rich_config_destroy(pointer)))
	if err != nil {
		return ErrABIMismatch
	}
	return nil
}

// validateBufferShape rejects inconsistent descriptors without dereferencing
// them. Receipt authenticity remains native registry state: this binding only
// receives result descriptors from the exact negotiated native library and
// never accepts a caller-constructed descriptor through its public API.
func validateBufferShape(b C.RichClickBuffer) error {
	if b.data == nil && b.len == 0 && b.receipt == 0 {
		return nil
	}
	if b.data == nil || b.len == 0 || b.receipt == 0 || uint64(b.len) > uint64(C.RICH_CLICK_MAX_BORROWED_BYTES) || uint64(b.len) > uint64(math.MaxInt) {
		return ErrABIMismatch
	}
	return nil
}

func copyBuffer(b C.RichClickBuffer) ([]byte, error) {
	if err := validateBufferShape(b); err != nil {
		return nil, err
	}
	if b.len == 0 {
		return []byte{}, nil
	}
	return C.GoBytes(unsafe.Pointer(b.data), C.int(b.len)), nil
}

func validateFailure(f C.RichClickFailure) error {
	if f.struct_size != C.sizeof_RichClickFailure || f.domain > C.RICH_CLICK_FAILURE_PANIC || f.has_snapshot_offset > 1 || f.reserved_u32 != 0 {
		return ErrABIMismatch
	}
	for _, v := range f.reserved_u8 {
		if v != 0 {
			return ErrABIMismatch
		}
	}
	if (f.has_snapshot_offset == 0 && f.snapshot_offset != 0) || validateBufferShape(f.field_path) != nil || validateBufferShape(f.diagnostic) != nil {
		return ErrABIMismatch
	}
	if uint64(f.field_path.len) > uint64(C.RICH_CLICK_MAX_FAILURE_TEXT_BYTES) || uint64(f.diagnostic.len) > uint64(C.RICH_CLICK_MAX_FAILURE_TEXT_BYTES) {
		return ErrABIMismatch
	}
	neutralPath := f.field_path.data == nil && f.field_path.len == 0 && f.field_path.receipt == 0
	neutralDiagnostic := f.diagnostic.data == nil && f.diagnostic.len == 0 && f.diagnostic.receipt == 0
	if f.domain == C.RICH_CLICK_FAILURE_NONE && (f.detail_code != 0 || f.has_snapshot_offset != 0 || !neutralPath || !neutralDiagnostic) {
		return ErrABIMismatch
	}
	offsetAbsent := f.has_snapshot_offset == 0 && f.snapshot_offset == 0
	switch f.domain {
	case C.RICH_CLICK_FAILURE_NONE:
	case C.RICH_CLICK_FAILURE_SNAPSHOT:
		if f.has_snapshot_offset == 0 && f.snapshot_offset != 0 {
			return ErrABIMismatch
		}
	case C.RICH_CLICK_FAILURE_PANIC:
		if f.detail_code != 0 || !offsetAbsent {
			return ErrABIMismatch
		}
	case C.RICH_CLICK_FAILURE_ARGUMENT, C.RICH_CLICK_FAILURE_CONFIG, C.RICH_CLICK_FAILURE_RENDER:
		if !offsetAbsent {
			return ErrABIMismatch
		}
	default:
		return ErrABIMismatch
	}
	return nil
}

func receiptIsNeutral(receipt C.RichClickRenderReceipt) bool {
	if receipt.operation != 0 || receipt.output_mode != 0 || receipt.output_len != 0 || receipt.config_fingerprint != 0 {
		return false
	}
	for _, value := range receipt.input_sha256 {
		if value != 0 {
			return false
		}
	}
	for _, value := range receipt.reserved {
		if value != 0 {
			return false
		}
	}
	return true
}

func validateReceipt(receipt C.RichClickRenderReceipt, operation Operation, mode OutputMode, outputLength uint64, digest [32]byte) error {
	if receipt.operation != C.uint32_t(operation) || receipt.output_mode != C.uint32_t(mode) || uint64(receipt.output_len) != outputLength {
		return ErrABIMismatch
	}
	for _, value := range receipt.reserved {
		if value != 0 {
			return ErrABIMismatch
		}
	}
	for index := range digest {
		if byte(receipt.input_sha256[index]) != digest[index] {
			return ErrABIMismatch
		}
	}
	return nil
}

func nativeRender(operation Operation, snapshot []byte, state *configState) (Rendered, error) {
	if uint64(len(snapshot)) > uint64(C.RICH_CLICK_MAX_BORROWED_BYTES) {
		return Rendered{}, ErrLimitExceeded
	}
	var data *C.uint8_t
	if len(snapshot) != 0 {
		data = (*C.uint8_t)(unsafe.Pointer(unsafe.SliceData(snapshot)))
	}
	state.mu.RLock()
	defer state.mu.RUnlock()
	if state.closed || state.ptr == nil {
		return Rendered{}, ErrInvalidState
	}
	r := C.go_rich_render(C.uint32_t(operation), data, C.uint64_t(len(snapshot)), state.ptr)
	runtime.KeepAlive(snapshot)
	resultCode := ErrorCode(r.result)
	domain := FailureDomain(r.failure.domain)
	detailCode := uint32(r.failure.detail_code)
	hasSnapshotOffset := r.failure.has_snapshot_offset != 0
	snapshotOffset := uint64(r.failure.snapshot_offset)
	outputValid := validateBufferShape(r.output)
	failureValid := validateFailure(r.failure)
	var output []byte
	if outputValid == nil {
		output, outputValid = copyBuffer(r.output)
	}
	var path, diagnostic []byte
	if failureValid == nil {
		path, failureValid = copyBuffer(r.failure.field_path)
	}
	if failureValid == nil {
		diagnostic, failureValid = copyBuffer(r.failure.diagnostic)
	}
	bufferDestroy := resultError(uint32(C.go_rich_buffer_destroy(&r.output)))
	failureDestroy := resultError(uint32(C.go_rich_failure_destroy(&r.failure)))
	if outputValid != nil || failureValid != nil || bufferDestroy != nil || failureDestroy != nil {
		return Rendered{}, ErrABIMismatch
	}
	if nativeErr := resultError(uint32(r.result)); nativeErr != nil {
		if errors.Is(nativeErr, ErrABIMismatch) || len(output) != 0 || !receiptIsNeutral(r.receipt) || domain == FailureNone {
			return Rendered{}, ErrABIMismatch
		}
		var offset *uint64
		if hasSnapshotOffset {
			value := snapshotOffset
			offset = &value
		}
		return Rendered{}, &FailureError{Code: resultCode, Domain: domain, DetailCode: detailCode, SnapshotOffset: offset, FieldPath: string(path), Diagnostic: string(diagnostic)}
	}
	digest := sha256.Sum256(snapshot)
	if validateReceipt(r.receipt, operation, state.outputMode, uint64(len(output)), digest) != nil || domain != FailureNone {
		return Rendered{}, ErrABIMismatch
	}
	var nativeDigest [32]byte
	for i := range nativeDigest {
		nativeDigest[i] = byte(r.receipt.input_sha256[i])
	}
	if digest != nativeDigest {
		return Rendered{}, ErrABIMismatch
	}
	return Rendered{Bytes: output, Receipt: Receipt{Operation: operation, OutputMode: OutputMode(r.receipt.output_mode), InputSHA256: nativeDigest,
		OutputLength: uint64(r.receipt.output_len), ConfigFingerprint: uint64(r.receipt.config_fingerprint)}}, nil
}

func malformedDescriptorChecksForTest() error {
	pointer := C.malloc(1)
	if pointer == nil {
		return fmt.Errorf("test allocation failed")
	}
	defer C.free(pointer)
	bad := C.RichClickBuffer{data: (*C.uint8_t)(pointer), len: 0, receipt: 1}
	if validateBufferShape(bad) == nil {
		return fmt.Errorf("accepted malformed buffer")
	}
	f := C.RichClickFailure{struct_size: C.sizeof_RichClickFailure, domain: C.RICH_CLICK_FAILURE_NONE, has_snapshot_offset: 1}
	if validateFailure(f) == nil {
		return fmt.Errorf("accepted malformed failure")
	}
	if C.go_rich_test_malformed_receipts() == 0 {
		return fmt.Errorf("native malformed receipt validation failed")
	}
	digest := sha256.Sum256([]byte("receipt"))
	receipt := C.RichClickRenderReceipt{operation: C.RICH_CLICK_OPERATION_HELP, output_mode: C.RICH_CLICK_OUTPUT_PLAIN, output_len: 7}
	for index := range digest {
		receipt.input_sha256[index] = C.uint8_t(digest[index])
	}
	if validateReceipt(receipt, OperationHelp, OutputPlain, 7, digest) != nil {
		return fmt.Errorf("rejected valid receipt")
	}
	receipt.reserved[0] = 1
	if validateReceipt(receipt, OperationHelp, OutputPlain, 7, digest) == nil {
		return fmt.Errorf("accepted malformed receipt")
	}
	return nil
}
