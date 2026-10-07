package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../../crates/bang-engine/target/release -lbang_engine -lm -ldl -lpthread
#include <stddef.h>
#include <stdlib.h>

extern int bang_run(const unsigned char* ptr, size_t len);
extern int bang_run_ts(const unsigned char* ptr, size_t len);

// export された Go 関数 goHostCall を C 関数ポインタとして Rust に渡すための橋。
// Rust の Host ABI から Go へ OS機能を呼び出せる。
// 定義本体は bridge.c に置く (cgo の preamble は複数TUに複製されるため)。
void register_host();
*/
import "C"

import (
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"time"
	"unsafe"
)

//export goHostCall
func goHostCall(module *C.char, op *C.char, argv **C.char, argc C.int) *C.char {
	m := C.GoString(module)
	o := C.GoString(op)
	args := make([]string, int(argc))
	if argc > 0 {
		ptrs := unsafe.Slice(argv, int(argc))
		for i := range args {
			args[i] = C.GoString(ptrs[i])
		}
	}
	switch m {
	case "console":
		if o == "log" {
			fmt.Println(strings.Join(args, " "))
			return C.CString("")
		}
	case "fs":
		switch o {
		case "readFile":
			data, err := os.ReadFile(args[0])
			if err != nil {
				return C.CString("ERR:" + err.Error())
			}
			return C.CString(string(data))
		case "writeFile":
			if err := os.WriteFile(args[0], []byte(args[1]), 0o644); err != nil {
				return C.CString("ERR:" + err.Error())
			}
			return C.CString("ok")
		}
	case "process":
		switch o {
		case "argv":
			return C.CString(strings.Join(os.Args, " "))
		case "env":
			if len(args) > 0 {
				return C.CString(os.Getenv(args[0]))
			}
			return C.CString("")
		case "exit":
			code := 0
			if len(args) > 0 {
				if n, err := strconv.Atoi(args[0]); err == nil {
					code = n
				}
			}
			os.Exit(code)
		}
	case "http":
		if o == "fetch" {
			return C.CString(doFetch(args[0]))
		}
	}
	return C.CString("ERR:unknown " + m + "." + o)
}

func doFetch(url string) string {
	client := &http.Client{Timeout: 8 * time.Second}
	resp, err := client.Get(url)
	if err != nil {
		return "ERR:" + err.Error()
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(io.LimitReader(resp.Body, 4096))
	if err != nil {
		return "ERR:" + err.Error()
	}
	return string(body)
}

func main() {
	C.register_host()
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

	var rc C.int
	switch strings.ToLower(filepath.Ext(path)) {
	case ".ts", ".mts", ".cts":
		rc = C.bang_run_ts((*C.uchar)(unsafe.Pointer(&data[0])), C.size_t(len(data)))
	default:
		rc = C.bang_run((*C.uchar)(unsafe.Pointer(&data[0])), C.size_t(len(data)))
	}
	os.Exit(int(rc))
}
