import io

p = "projects/software/bang-runtime/crates/bang-engine/src/vm.rs"
s = io.open(p, encoding="utf-8").read()

old = """            other => Err(format!("プロパティアクセス不可: {other:?}")),
        }
    }

    /// プロパティ設定。オブジェクトはフィールド更新、配列は添字/ push のみ許可。"""
new = """            Value::Func(_) => {
                // 関数オブジェクトの name / length を読めるようにする
                // (名前付き関数式の `fn.name` 判定に使われる)。
                match name.as_str() {
                    "name" => Ok(Value::StrHost(
                        self.heap
                            .get_func(obj)
                            .map(|f| f.name.clone())
                            .unwrap_or_default(),
                    )),
                    "length" => Ok(Value::Number(
                        self.heap.get_func(obj).map(|f| f.params.len()).unwrap_or(0) as f64,
                    )),
                    other => Err(format!("未対応の関数プロパティ: {other}")),
                }
            }
            other => Err(format!("プロパティアクセス不可: {other:?}")),
        }
    }

    /// プロパティ設定。オブジェクトはフィールド更新、配列は添字/ push のみ許可。"""
assert s.count(old) == 1, ("get_member func", s.count(old))
s = s.replace(old, new, 1)
io.open(p, "w", encoding="utf-8").write(s)
print("func props ok")
