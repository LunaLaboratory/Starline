//! C ABI 層。Go Host から cgo 経由で呼び出される。

use std::ffi::CStr;
use std::os::raw::{c_char, c_int};

use crate::vm::{StdHost, Vm};

/// C の argv (char* 配列) を Rust の Vec<String> へ変換する。
/// # Safety
/// argv は argc 個の有効な C 文字列ポインタを指すこと。
unsafe fn read_argv(argc: c_int, argv: *const *const c_char) -> Vec<String> {
    if argv.is_null() || argc <= 0 {
        return vec!["bang".to_string()];
    }
    let slice = std::slice::from_raw_parts(argv, argc as usize);
    slice
        .iter()
        .map(|p| {
            if p.is_null() {
                String::new()
            } else {
                CStr::from_ptr(*p).to_string_lossy().into_owned()
            }
        })
        .collect()
}

/// Rust内部から使う実行入口 (C ABI と同じ処理)。
pub fn run_source_stdhost(src: &str) -> Result<(), String> {
    Vm::new(StdHost).run_source(src)
}

/// argv 付きの実行入口 (Go CLI / run_file が使う)。
pub fn run_source_argv_stdhost(src: &str, argv: &[String]) -> Result<(), String> {
    let ast = crate::parser::parse(src)?;
    let ops = crate::compiler::compile(&ast)?;
    let mut vm = Vm::new(StdHost);
    vm.set_argv(argv);
    vm.run(&ops)
}

/// TypeScript ソースの実行入口。型は剥がしてBang内部ASTへ変換する。
pub fn run_source_ts_stdhost(src: &str) -> Result<(), String> {
    let ast = crate::parser::parse_ts(src)?;
    let ops = crate::compiler::compile(&ast)?;
    Vm::new(StdHost).run(&ops)
}

/// TypeScript の argv 付き実行入口。
pub fn run_source_ts_argv_stdhost(src: &str, argv: &[String]) -> Result<(), String> {
    let ast = crate::parser::parse_ts(src)?;
    let ops = crate::compiler::compile(&ast)?;
    let mut vm = Vm::new(StdHost);
    vm.set_argv(argv);
    vm.run(&ops)
}

/// Test262用の実行入口。`assert` / `Test262Error` / `$262` を導入してから実行する。
/// harness の assert.js / sta.js を読む代わりに、frontmatter の `includes:` に
/// 応じた生成プリュードを前置し、Rust 組込みと合わせて同等の検査を行う。
pub fn run_source_test262(src: &str) -> Result<(), String> {
    run_source_test262_with_preprocessor(src, crate::test262_harness::preprocess)
}

/// Explicit frozen-v1 replay entry point. New runner invocations use v2.
pub fn run_source_test262_v1(src: &str) -> Result<(), String> {
    run_source_test262_with_preprocessor(src, crate::test262_harness::preprocess_v1)
}

fn run_source_test262_with_preprocessor(
    src: &str,
    preprocess: fn(&str) -> String,
) -> Result<(), String> {
    let src = preprocess(src);
    let ast = crate::parser::parse(&src)?;
    let ops = crate::compiler::compile(&ast)?;
    let mut vm = Vm::new(StdHost);
    vm.install_test262();
    vm.run(&ops)
}

/// Test262 module entry point.  Unlike `run_source_test262`, this evaluates the
/// file as a *module* and pre-registers every sibling `.js` file as a module so
/// that relative specifiers such as `./helper_FIXTURE.js` resolve.
///
/// Test262 stores module fixtures next to the test file, while the engine's
/// module registry is a flat specifier -> source map with no filesystem
/// loader.  Registering the siblings under both `./name.js` and `name.js`
/// keys removes the runner artifact "Module not found: ./..._FIXTURE.js"
/// without changing normal (non-Test262) module semantics.
pub fn run_module_test262_file(path: &str) -> Result<(), String> {
    run_module_test262_file_with_preprocessor(path, crate::test262_harness::preprocess)
}

/// Explicit frozen-v1 module replay entry point.
pub fn run_module_test262_file_v1(path: &str) -> Result<(), String> {
    run_module_test262_file_with_preprocessor(path, crate::test262_harness::preprocess_v1)
}

fn run_module_test262_file_with_preprocessor(
    path: &str,
    preprocess: fn(&str) -> String,
) -> Result<(), String> {
    use std::path::Path;

    let path = Path::new(path);
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .ok_or_else(|| format!("invalid module path: {path:?}"))?;
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let mut vm = Vm::new(StdHost);
    vm.install_test262();

    // Fixture discovery is intentionally limited to the test's own directory:
    // every relative specifier used by `test/language/module-code` is `./name.js`
    // and the referenced helper lives next to the test file.
    let mut siblings: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read fixture directory {dir:?}: {e}"))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.path().is_file()
                && entry.file_name().to_string_lossy().ends_with(".js")
        })
        .collect();
    siblings.sort_by_key(|e| e.file_name());
    for entry in &siblings {
        let sibling = entry.file_name().to_string_lossy().into_owned();
        let source = std::fs::read_to_string(entry.path())
            .map_err(|e| format!("cannot read fixture {sibling}: {e}"))?;
        let source = preprocess(&source);
        vm.register_module(&format!("./{sibling}"), &source);
        vm.register_module(&sibling, &source);
    }

    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read module {path:?}: {e}"))?;
    let source = preprocess(&source);
    vm.register_module(&name, &source);
    vm.eval_module(&name)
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

/// argv 付きの実行入口。Go Host が `process.argv` を渡すために使う。
/// 2aac103互換の受皿でもある `bang_set_host` は現行の StdHost 経路では
/// Host 注入を使わないため何もしない (bridge.c のリンクを通すための暫定措置)。
/// (設計統合が決まるまで)
#[no_mangle]
pub unsafe extern "C" fn bang_set_host(_f: *const std::os::raw::c_void) {}
/// is_ts: 0=JS, 0以外=TS。argc/argv は C の慣習どおり (argv[0] は実行名)。
/// # Safety
/// ptr/len は有効な UTF-8 領域、argv は argc 個の C 文字列を指すこと。
#[no_mangle]
pub unsafe extern "C" fn bang_run_with_argv(
    ptr: *const u8,
    len: usize,
    is_ts: c_int,
    argc: c_int,
    argv: *const *const c_char,
) -> c_int {
    if ptr.is_null() {
        return 1;
    }
    let bytes = std::slice::from_raw_parts(ptr, len);
    let src = match std::str::from_utf8(bytes) {
        Ok(s) => s,
        Err(_) => return 1,
    };
    let argv_vec = read_argv(argc, argv);
    let result = if is_ts != 0 {
        run_source_ts_argv_stdhost(src, &argv_vec)
    } else {
        run_source_argv_stdhost(src, &argv_vec)
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bang error: {e}");
            1
        }
    }
}
