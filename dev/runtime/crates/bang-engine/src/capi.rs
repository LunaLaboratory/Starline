//! C ABI 層。Go Host から cgo 経由で呼び出される。

use std::os::raw::c_int;

use crate::vm::{StdHost, Vm};

/// JSソースを実行する。戻り値: 0=成功, 1=エラー (メッセージはstderr)。
/// # Safety
/// ptr/len は有効な UTF-8 領域を指すこと。
#[no_mangle]
pub unsafe extern "C" fn bang_run(ptr: *const u8, len: usize) -> c_int {
    if ptr.is_null() {
        return 1;
    }
    let bytes = std::slice::from_raw_parts(ptr, len);
    let src = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let mut vm = Vm::new(StdHost);
    match vm.run_source(src) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bang error: {e}");
            1
        }
    }
}
