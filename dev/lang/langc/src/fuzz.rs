//! 破壊的入力に対するpanic耐性テスト。
//!
//! lexer/parser/checkerは `Err` を返すこと。panic・無限ループ禁止。

#[cfg(test)]
mod tests {
    use crate::{checker::check, lexer::lex, parser::parse};

    /// 依存なしのxorshift。
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x
        }

        fn pick<'a>(&mut self, xs: &'a [&str]) -> &'a str {
            xs[(self.next() % xs.len() as u64) as usize]
        }
    }

    const PIECES: &[&str] = &[
        "fn", "let", "mut", "if", "else", "while", "for", "in", "return", "struct", "law",
        "unsafe", "par", "x", "Point", "(", ")", "{", "}", "[", "]", ",", ".", "..", ":",
        "->", "=", "==", "!=", "<", ">", "<=", ">=", "&&", "||", "+", "-", "*", "/", "%",
        "^", "?", "!", "&", "\"", "'", "0", "1", "i32", "Result", " ", " ", "\n", "\n",
        "_", "@", "$", "\\", "true",
    ];

    fn run_all(src: &str) {
        let toks = match lex(src) {
            Ok(t) => t,
            Err(_) => return,
        };
        let items = match parse(toks) {
            Ok(v) => v,
            Err(_) => return,
        };
        let _ = check(&items);
    }

    #[test]
    fn no_panic_on_soup() {
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        for _ in 0..300 {
            let n = 5 + (rng.next() % 40) as usize;
            let mut s = String::new();
            for _ in 0..n {
                s.push_str(rng.pick(PIECES));
            }
            run_all(&s);
        }
    }

    #[test]
    fn tricky_cases() {
        for src in [
            "fn f(\n",
            "fn f() {",
            "\"abc",
            "'ab'",
            "((((((((((1))))))))))",
            "let x = ",
            "Point { x: ",
            "&mut ",
            "p^ = ",
            "a????",
            "0..",
            "..n",
            "0...n",
            "if if if",
            "fn fn fn",
            "\n\n\n",
            "let let let = = =",
            "\"\\q\"",
            "99999999999999999999999",
            "x: i32",
            "-> -> ->",
            "par par par",
            "law law law",
        ] {
            run_all(src);
        }
    }

    #[test]
    fn deep_nesting() {
        // 再帰下降のため深すぎは避け、中程度で検証する。
        let mut s = String::from("fn f() -> i32\n    ");
        for _ in 0..50 {
            s.push_str("if true\n    ");
        }
        s.push_str("1\n");
        run_all(&s);
        let mut e = String::from("fn f() -> i32\n    ");
        e.push_str(&"(".repeat(200));
        e.push('1');
        e.push_str(&")".repeat(200));
        e.push('\n');
        run_all(&e);
    }
}
