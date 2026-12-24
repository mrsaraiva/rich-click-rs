//go:build !cgo

package richclick

// Fail clearly instead of exposing a partial implementation when cgo is off.
const richClickRequiresCGOAndTargetMatchingNativeArtifacts = 1

var _ [0 - richClickRequiresCGOAndTargetMatchingNativeArtifacts]byte
