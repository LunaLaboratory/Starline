//! C ABI 層。Go Host から cgo 経由で呼び出される。

use std::os::raw::c_int;
use std::sync::OnceLock;

use crate::vm::{StdHost, Vm};

/// Go Host から登録する関数ポインタ型。
/// 引数は module/op/argc/argv (C文字列の配列)。戻り値は malloc された C文字列か NULL。
pub type HostBridge = extern "C" fn(
    *const std::os::raw::c_char,
    *const std::os::raw::c_char,
    *const *const std::os::raw::c_char,
    c_int,
) -> *mut std::os::raw::c_char;

static HOST_BRIDGE: OnceLock<HostBridge> = OnceLock::new();

/// Go Host が自身の entry point を登録する。
/// # Safety
/// f は有効な関数ポインタであること。
#[no_mangle]
pub unsafe extern "C" fn bang_set_host(f: HostBridge) {
    let _ = HOST_BRIDGE.set(f);
}

extern "C" {
    fn free(ptr: *mut core::ffi::c_void);
}

/// Go Host へ呼び出す。Rust/Vm からBuiltin 経由で呼ばれる。
pub fn host_call(module: &str, operation: &str, args: &[crate::gc::Value]) -> Option<crate::gc::Value> {
    let f = *HOST_BRIDGE.get()?;
    let m = std::ffi::CString::new(module).ok()?;
    let o = std::ffi::CString::new(operation).ok()?;
    let arg_strs: Vec<std::ffi::CString> = args
        .iter()
        .map(|v| std::ffi::CString::new(crate::vm::display_host_value(v)).unwrap_or_default())
        .collect();
    let ptrs: Vec<*const std::os::raw::c_char> =
        arg_strs.iter().map(|s| s.as_ptr()).collect();
    let ret = f(m.as_ptr(), o.as_ptr(), ptrs.as_ptr(), ptrs.len() as c_int);
    if ret.is_null() {
        return Some(crate::gc::Value::Undefined);
    }
    let s = unsafe { std::ffi::CStr::from_ptr(ret) }
        .to_string_lossy()
        .into_owned();
    unsafe { free(ret as *mut core::ffi::c_void) };
    Some(crate::gc::Value::StrHost(s))
}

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
