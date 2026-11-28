package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../../crates/starail-engine/target/release -lstarail_engine -lm -ldl -lpthread
#include <stddef.h>
#include <stdlib.h>
extern int starail_run(const unsigned char* ptr, size_t len);
extern int starail_run_ts(const unsigned char* ptr, size_t len);
extern int starail_run_with_argv(const unsigned char* ptr, size_t len, int is_ts, int argc, char** argv);
*/
import "C"

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"unsafe"
)

//export goHostCall
func goHostCall(module *C.char, op *C.char, argv **C.char, argc C.int) *C.char {
	// 2aac103互換の受皿。現行 main は starail_run_with_argv 経路を使い、
	// Go 側 Host 逆コールは行わないため常に ERR を返す
	// (bridge.c のリンクを通すための暫定措置。設計統合が決まるまで)。
	return C.CString("ERR:host-reverse-call is not enabled in this build")
}

func main() {
	if len(os.Args) < 3 || os.Args[1] != "run" {
		fmt.Fprintln(os.Stderr, "usage: starail run <file.js|file.ts> [args...]")
		fmt.Fprintln(os.Stderr, "  script args are visible as process.argv[2:]")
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
	isTS := 0
	switch strings.ToLower(filepath.Ext(path)) {
	case ".ts", ".mts", ".cts":
		isTS = 1
	}

	// process.argv は ["starail", <file>, args...] (Node.js と同じ並び)。
	argv := append([]string{"starail", path}, os.Args[3:]...)
	cArgv := make([]*C.char, len(argv))
	for i, s := range argv {
		cArgv[i] = C.CString(s)
		defer C.free(unsafe.Pointer(cArgv[i]))
	}
	rc := C.starail_run_with_argv(
		(*C.uchar)(unsafe.Pointer(&data[0])),
		C.size_t(len(data)),
		C.int(isTS),
		C.int(len(cArgv)),
		(**C.char)(unsafe.Pointer(&cArgv[0])),
	)
	os.Exit(int(rc))
}
