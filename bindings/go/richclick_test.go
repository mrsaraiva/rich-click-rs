//go:build cgo

package richclick

import (
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"os"
	"runtime"
	"strings"
	"sync"
	"testing"
)

func fixture(t *testing.T, name string) []byte {
	t.Helper()
	hexBytes, err := os.ReadFile("testdata/" + name + ".hex")
	if err != nil {
		t.Fatal(err)
	}
	decoded, err := hex.DecodeString(strings.TrimSpace(string(hexBytes)))
	if err != nil {
		t.Fatal(err)
	}
	return decoded
}

func renderer(t *testing.T, mode OutputMode) *Renderer {
	t.Helper()
	config, err := DefaultConfig()
	if err != nil {
		t.Fatal(err)
	}
	config.OutputMode = mode
	r, err := NewRenderer(config)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if err := r.Close(); err != nil {
			t.Error(err)
		}
	})
	return r
}

func TestABIConfigAndMalformedDescriptors(t *testing.T) {
	if err := EnsureABI(); err != nil {
		t.Fatal(err)
	}
	if err := malformedDescriptorChecksForTest(); err != nil {
		t.Fatal(err)
	}
	config, err := DefaultConfig()
	if err != nil {
		t.Fatal(err)
	}
	config.OutputMode = 999
	if _, err := NewRenderer(config); !errors.Is(err, ErrInvalidArgument) {
		t.Fatalf("invalid mode error = %v", err)
	}
	config, _ = DefaultConfig()
	config.Limits.MaxOutputBytes = 0
	if _, err := NewRenderer(config); !errors.Is(err, ErrLimitExceeded) {
		t.Fatalf("zero output budget error = %v", err)
	}
}

func TestRenderCopiesReceiptsAndStructuredFailures(t *testing.T) {
	help := fixture(t, "canonical_help")
	r := renderer(t, OutputPlain)
	result, err := r.RenderHelp(help)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(result.Bytes), "--shout") || strings.Contains(string(result.Bytes), "\x1b[") {
		t.Fatalf("plain output = %q", result.Bytes)
	}
	if result.Receipt.Operation != OperationHelp || result.Receipt.OutputMode != OutputPlain || result.Receipt.OutputLength != uint64(len(result.Bytes)) {
		t.Fatalf("receipt = %+v", result.Receipt)
	}
	if result.Receipt.InputSHA256 != sha256.Sum256(help) {
		t.Fatal("receipt input digest mismatch")
	}
	help[0] ^= 0xff
	if !strings.Contains(string(result.Bytes), "bindings-core") {
		t.Fatal("output aliases input or native storage")
	}
	result.Bytes[0] ^= 0xff

	_, err = r.RenderHelp(fixture(t, "canonical_error"))
	var failure *FailureError
	if !errors.As(err, &failure) || !errors.Is(err, ErrSnapshot) {
		t.Fatalf("failure = %#v", err)
	}
	if failure.Domain != FailureSnapshot || failure.FieldPath != "snapshot.kind" || failure.Diagnostic == "" {
		t.Fatalf("structured failure = %+v", failure)
	}
	if _, err := r.RenderHelp([]byte{0xff}); !errors.Is(err, ErrSnapshot) {
		t.Fatalf("malformed snapshot error = %v", err)
	}
}

func TestANSIErrorAndSharedClose(t *testing.T) {
	r := renderer(t, OutputANSI)
	copyRenderer := *r
	result, err := copyRenderer.RenderError(fixture(t, "canonical_error"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(result.Bytes), "Missing argument NAME") || !strings.Contains(string(result.Bytes), "\x1b[") {
		t.Fatalf("ANSI output = %q", result.Bytes)
	}
	if err := r.Close(); err != nil {
		t.Fatal(err)
	}
	if _, err := copyRenderer.RenderError(fixture(t, "canonical_error")); !errors.Is(err, ErrInvalidState) {
		t.Fatalf("closed copy error = %v", err)
	}
	if err := copyRenderer.Close(); err != nil {
		t.Fatal(err)
	}
}

func TestConcurrentRendering(t *testing.T) {
	r := renderer(t, OutputPlain)
	help := fixture(t, "canonical_help")
	const workers = 16
	var wg sync.WaitGroup
	errorsSeen := make(chan error, workers)
	for i := 0; i < workers; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := 0; j < 20; j++ {
				out, err := r.RenderHelp(help)
				if err != nil {
					errorsSeen <- err
					return
				}
				if out.Receipt.OutputLength != uint64(len(out.Bytes)) {
					errorsSeen <- ErrABIMismatch
					return
				}
			}
		}()
	}
	wg.Wait()
	close(errorsSeen)
	for err := range errorsSeen {
		t.Fatal(err)
	}
}

func TestConcurrentCloseAndSharedLifetime(t *testing.T) {
	config, err := DefaultConfig()
	if err != nil {
		t.Fatal(err)
	}
	r, err := NewRenderer(config)
	if err != nil {
		t.Fatal(err)
	}
	copyRenderer := *r
	r = nil
	runtime.GC()
	snapshot := fixture(t, "canonical_help")
	if _, err := copyRenderer.RenderHelp(snapshot); err != nil {
		t.Fatalf("shared owner finalized early: %v", err)
	}

	const workers = 8
	start := make(chan struct{})
	errorsSeen := make(chan error, workers)
	var wg sync.WaitGroup
	for index := 0; index < workers; index++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			<-start
			_, renderErr := copyRenderer.RenderHelp(snapshot)
			if renderErr != nil && !errors.Is(renderErr, ErrInvalidState) {
				errorsSeen <- renderErr
			}
		}()
	}
	close(start)
	if err := copyRenderer.Close(); err != nil {
		t.Fatal(err)
	}
	wg.Wait()
	close(errorsSeen)
	for err := range errorsSeen {
		t.Fatal(err)
	}
	if _, err := copyRenderer.RenderHelp(snapshot); !errors.Is(err, ErrInvalidState) {
		t.Fatalf("post-close render = %v", err)
	}
}

func TestZeroValues(t *testing.T) {
	var r Renderer
	if _, err := r.RenderHelp([]byte{1}); !errors.Is(err, ErrInvalidState) {
		t.Fatalf("zero renderer = %v", err)
	}
	if err := r.Close(); err != nil {
		t.Fatal(err)
	}
	if _, err := renderer(t, OutputPlain).RenderHelp(nil); !errors.Is(err, ErrSnapshot) {
		t.Fatalf("empty snapshot = %v", err)
	}
}
