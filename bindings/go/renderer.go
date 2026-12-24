//go:build cgo

package richclick

type Operation uint32

const (
	OperationHelp  Operation = 1
	OperationError Operation = 2
)

type Receipt struct {
	Operation         Operation
	OutputMode        OutputMode
	InputSHA256       [32]byte
	OutputLength      uint64
	ConfigFingerprint uint64
}

type Rendered struct {
	Bytes   []byte
	Receipt Receipt
}

func (r *Renderer) RenderHelp(snapshot []byte) (Rendered, error) {
	if r == nil || r.state == nil {
		return Rendered{}, ErrInvalidState
	}
	return nativeRender(OperationHelp, snapshot, r.state)
}

func (r *Renderer) RenderError(snapshot []byte) (Rendered, error) {
	if r == nil || r.state == nil {
		return Rendered{}, ErrInvalidState
	}
	return nativeRender(OperationError, snapshot, r.state)
}
