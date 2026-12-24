//go:build cgo

package richclick

import (
	"runtime"
	"sync"
	"unsafe"
)

type OutputMode uint32

const (
	OutputPlain OutputMode = 1
	OutputANSI  OutputMode = 2
)

type ANSIColor uint32

const (
	ANSIStandard  ANSIColor = 1
	ANSIEightBit  ANSIColor = 2
	ANSITrueColor ANSIColor = 3
)

// Limits are finite per-config decode and render budgets. Zero means zero.
type Limits struct {
	MaxOutputBytes     uint64
	MaxTotalBytes      uint64
	MaxRecords         uint64
	MaxFieldsPerRecord uint64
	MaxVectorElements  uint64
	MaxStringBytes     uint64
	MaxRecordDepth     uint64
}

// Config contains the complete configuration surface supported by pre-v1.
// Only the renderer-default theme exists in this ABI slice.
type Config struct {
	Width      uint32
	Height     uint32
	OutputMode OutputMode
	ANSIColor  ANSIColor
	Limits     Limits
}

// DefaultConfig obtains defaults from the loaded native library.
func DefaultConfig() (Config, error) { return nativeDefaultConfig() }

type configState struct {
	mu         sync.RWMutex
	ptr        unsafe.Pointer
	outputMode OutputMode
	closed     bool
}

// Renderer owns an immutable native configuration. Copies share ownership state.
type Renderer struct{ state *configState }

// NewRenderer validates config and freezes it into a concurrently readable native owner.
func NewRenderer(config Config) (*Renderer, error) {
	if err := EnsureABI(); err != nil {
		return nil, err
	}
	p, err := nativeNewConfig(cInputFromConfig(config))
	if err != nil {
		return nil, err
	}
	state := &configState{ptr: p, outputMode: config.OutputMode}
	runtime.SetFinalizer(state, (*configState).finalize)
	return &Renderer{state: state}, nil
}

func (s *configState) finalize() { _ = s.close() }
func (s *configState) close() error {
	if s == nil {
		return nil
	}
	s.mu.Lock()
	defer s.mu.Unlock()
	if s.closed {
		return nil
	}
	p := s.ptr
	s.ptr = nil
	s.closed = true
	runtime.SetFinalizer(s, nil)
	if p != nil {
		return nativeDestroyConfig(p)
	}
	return nil
}

// Close is idempotent and waits for concurrent renders to complete.
func (r *Renderer) Close() error {
	if r == nil {
		return nil
	}
	return r.state.close()
}
