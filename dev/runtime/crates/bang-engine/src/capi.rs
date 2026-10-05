//! C ABI 層。Go Host から cgo 経由で呼び出される。

use std::os::raw::c_int;

use crate::vm::{StdHost, Vm};

/// Rust内部から使う実行入口 (C ABI と同じ処理)。
pub fn run_source_stdhost(src: &str) -> Result<(), String> {
    Vm::new(StdHost).run_source(src)
}

/// TypeScript ソースの実行入口。型は剥がしてBang内部ASTへ変換する。
pub fn run_source_ts_stdhost(src: &str) -> Result<(), String> {
    let ast = crate::parser::parse_ts(src)?;
    let ops = crate::compiler::compile(&ast)?;
    Vm::new(StdHost).run(&ops)
}

/// 共通の実行処理 (C ABI 境界から呼ばれるため unsafe)。
/// # Safety
/// ptr/len は有効な UTF-8 領域を指すこと。
unsafe fn run_bytes(ptr: *const u8, len: usize, ts: bool) -> c_int {
    if ptr.is_null() {
        return 1;
    }
    let bytes = std::slice::from_raw_parts(ptr, len);
    let src = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let result = if ts {
        run_source_ts_stdhost(src)
    } else {
        run_source_stdhost(src)
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bang error: {e}");
            1
        }
    }
}

/// JSソースを実行する。戻り値: 0=成功, 1=エラー (メッセージはstderr)。
/// # Safety
/// ptr/len は有効な UTF-8 領域を指すこと。
#[no_mangle]
pub unsafe extern "C" fn bang_run(ptr: *const u8, len: usize) -> c_int {
    unsafe { run_bytes(ptr, len, false) }
}

/// TypeScript ソースを実行する。戻り値は bang_run と同じ。
/// # Safety
/// ptr/len は有効な UTF-8 領域を指すこと。
#[no_mangle]
pub unsafe extern "C" fn bang_run_ts(ptr: *const u8, len: usize) -> c_int {
    unsafe { run_bytes(ptr, len, true) }
}
