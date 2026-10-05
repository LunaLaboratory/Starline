package main

/*
#cgo LDFLAGS: -L${SRCDIR}/../../crates/bang-engine/target/release -lbang_engine -lm -ldl -lpthread
#include <stddef.h>
extern int bang_run(const unsigned char* ptr, size_t len);
*/
import "C"

import (
    "fmt"
    "os"
    "unsafe"
)

func main() {
    if len(os.Args) < 3 || os.Args[1] != "run" {
        fmt.Fprintln(os.Stderr, "usage: bang run <file.js>")
        os.Exit(2)
    }
    data, err := os.ReadFile(os.Args[2])
    if err != nil {
        fmt.Fprintln(os.Stderr, "read error:", err)
        os.Exit(2)
    }
    if len(data) == 0 {
        fmt.Fprintln(os.Stderr, "empty source")
        os.Exit(2)
    }
    rc := C.bang_run((*C.uchar)(unsafe.Pointer(&data[0])), C.size_t(len(data)))
    os.Exit(int(rc))
}
