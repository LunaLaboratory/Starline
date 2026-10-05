package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../../crates/bang-engine/target/release -lbang_engine -lm -ldl -lpthread
#include <stddef.h>
extern int bang_run(const unsigned char* ptr, size_t len);
extern int bang_run_ts(const unsigned char* ptr, size_t len);
*/
import "C"

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"unsafe"
)

func main() {
	if len(os.Args) < 3 || os.Args[1] != "run" {
		fmt.Fprintln(os.Stderr, "usage: bang run <file.js|file.ts>")
		os.Exit(2)
	}
	path := os.Args[2]
	data, err := os.ReadFile(path)
	if err != nil {
		fmt.Fprintln(os.Stderr, "read error:", err)
		os.Exit(2)
	}
	if len(data) == 0 {
		fmt.Fprintln(os.Stderr, "empty source")
		os.Exit(2)
	}

	// 拡張子で JS / TS を判定する (.tsx/.jsx は未対応)。
	var rc C.int
	switch strings.ToLower(filepath.Ext(path)) {
	case ".ts", ".mts", ".cts":
		rc = C.bang_run_ts((*C.uchar)(unsafe.Pointer(&data[0])), C.size_t(len(data)))
	default:
		rc = C.bang_run((*C.uchar)(unsafe.Pointer(&data[0])), C.size_t(len(data)))
	}
	os.Exit(int(rc))
}
