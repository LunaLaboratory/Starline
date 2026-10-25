import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

# 1) run のループを step_all に抽出する
old = """        loop {
            // アロケーションが閾値を超えたらGC (手動呼出しを待たない)。
            if self.heap.should_collect() {
                self.gc();
            }
            // 投げられた例外がある場合はcatch可能かを探索してから実行を再開する。
            if self.exception.is_some() {
                if !self.unwind_exception() {
                    let exc = self.exception.take().unwrap_or(Value::Undefined);
                    let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
                    return Err(format!("捕捉されなかった例外: {text}"));
                }
                continue;
            }
            let fi = match self.frames.len().checked_sub(1) {
                Some(i) => i,
                None => return Ok(()),
            };"""
new = """        self.step_all(1)
    }

    /// フレームが `min_frames` 個未満になるまで命令を実行する。
    /// - 戻り値 Ok(false): 止まった (min_frames 未満 = 呼出元の深さに戻った)
    /// - Ok(true): フレームが空になった (プログラム終了)
    /// - Err: 捕捉されなかった例外
    fn step_all(&mut self, min_frames: usize) -> Result<bool, String> {
        loop {
            // アロケーションが閾値を超えたらGC (手動呼出しを待たない)。
            if self.heap.should_collect() {
                self.gc();
            }
            // 投げられた例外がある場合はcatch可能かを探索してから実行を再開する。
            if self.exception.is_some() {
                if !self.unwind_exception() {
                    let exc = self.exception.take().unwrap_or(Value::Undefined);
                    let text = self.to_js_string(&exc).unwrap_or_else(|_| "?".into());
                    return Err(format!("捕捉されなかった例外: {text}"));
                }
                continue;
            }
            if self.frames.len() < min_frames {
                return Ok(false);
            }
            let fi = match self.frames.len().checked_sub(1) {
                Some(i) => i,
                None => return Ok(true),
            };"""
assert s.count(old) == 1, ("run loop", s.count(old))
s = s.replace(old, new, 1)

io.open(p, "w", encoding="utf-8").write(s)
print("run extracted")
