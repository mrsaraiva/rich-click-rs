//go:build cgo

package main

import (
	"encoding/hex"
	"fmt"
	"log"
	"os"
	"strings"

	richclick "github.com/mrsaraiva/rich-click-rs/bindings/go"
)

func main() {
	if len(os.Args) != 2 {
		log.Fatal("usage: demo HELP_SNAPSHOT_HEX_FILE")
	}
	raw, err := os.ReadFile(os.Args[1])
	if err != nil {
		log.Fatal(err)
	}
	snapshot, err := hex.DecodeString(strings.TrimSpace(string(raw)))
	if err != nil {
		log.Fatal(err)
	}
	config, err := richclick.DefaultConfig()
	if err != nil {
		log.Fatal(err)
	}
	config.OutputMode = richclick.OutputANSI
	renderer, err := richclick.NewRenderer(config)
	if err != nil {
		log.Fatal(err)
	}
	defer renderer.Close()
	result, err := renderer.RenderHelp(snapshot)
	if err != nil {
		log.Fatal(err)
	}
	fmt.Print(string(result.Bytes))
}
