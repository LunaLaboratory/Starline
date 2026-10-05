//! ネイティブビルド連携 (v0.1)。
//!
//! `langc --build file.lang [--rt runtime/lang_rt.c]`:
//! `.ll` を出し、PATH上のclangでruntimeとlinkして実行可能体を作る。
//! clangがなければ手動コマンドを表示する。

use std::path::{Path, PathBuf};
use std::process::Command;

/// clang探し。見つかればパスを返す。
pub fn find_clang() -> Option<PathBuf> {
    for name in ["clang", "clang.exe"] {
        if Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Some(PathBuf::from(name));
        }
    }
    None
}

/// 手動ビルドコマンド列 (clangなし時の表示・テスト用)。
pub fn build_commands(ll: &Path, rt: &Path, exe: &Path) -> Vec<String> {
    let obj = ll.with_extension("o");
    let rtobj = exe.with_extension("rt.o");
    vec![
        format!("clang -O2 -c {} -o {}", ll.display(), obj.display()),
        format!("clang -O2 -c {} -o {}", rt.display(), rtobj.display()),
        format!("clang {} {} -o {}", obj.display(), rtobj.display(), exe.display()),
    ]
}

/// .ll + runtimeをlinkしてexeを作る。clangなし時はコマンド表示のみ。
pub fn build_native(
    clang: &Path,
    ll: &Path,
    rt: &Path,
    exe: &Path,
) -> Result<(), String> {
    let obj = ll.with_extension("o");
    let rtobj = exe.with_extension("rt.o");
    let run = |args: &[&str]| -> Result<(), String> {
        let st = Command::new(clang)
            .args(args)
            .status()
            .map_err(|e| format!("cannot run clang: {e}"))?;
        if st.success() {
            Ok(())
        } else {
            Err(format!("clang failed: {}", args.join(" ")))
        }
    };
    run(&[
        "-O2",
        "-c",
        &ll.to_string_lossy(),
        "-o",
        &obj.to_string_lossy(),
    ])?;
    run(&[
        "-O2",
        "-c",
        &rt.to_string_lossy(),
        "-o",
        &rtobj.to_string_lossy(),
    ])?;
    run(&[
        &obj.to_string_lossy(),
        &rtobj.to_string_lossy(),
        "-o",
        &exe.to_string_lossy(),
    ])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_commands() {
        let cmds = build_commands(
            Path::new("hello.ll"),
            Path::new("runtime/lang_rt.c"),
            Path::new("hello.exe"),
        );
        assert_eq!(cmds.len(), 3);
        assert!(cmds[0].contains("hello.ll"));
        assert!(cmds[1].contains("lang_rt.c"));
        assert!(cmds[2].contains("hello.exe"));
    }
}
