"""check-encoding: テキストファイルの文字化け検査ツール.

使い方:
  tools check <file...>

検査内容:
  1. UTF-8として読めるか (BOMなしUTF-8を正とする)
  2. 代替文字 U+FFFD の有無
  3. latin-1誤読由来の疑わしい制御文字・孤立サロゲートの有無
  4. 改行コードの混在 (CRLF/LF/CR)

終了コード: 異常があれば1、なければ0。詳細はstdout。
仕様書等のcommit前に通すこと。
"""
import sys

SUSPICIOUS = ["\ufffd"]  # U+FFFD REPLACEMENT CHARACTER (文字リテラル直書き禁止)


def check(path: str) -> list[str]:
    problems: list[str] = []
    try:
        with open(path, "rb") as f:
            raw = f.read()
    except OSError as e:
        return [f"read-error: {e}"]
    if not raw:
        return ["empty"]
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as e:
        return [f"not-utf8: {e}"]
    if raw.startswith(b"\xef\xbb\xbf"):
        problems.append("has-bom")
    for s in SUSPICIOUS:
        if s in text:
            problems.append(f"replacement-char({s}) found")
            break
    # C1制御文字の混入 (正当な改行・タブを除く) は誤読の疑い
    for ch in text:
        o = ord(ch)
        if 0x80 <= o <= 0x9F and ch not in ("\t", "\n", "\r"):
            problems.append(f"suspicious-c1-char U+{o:04X}")
            break
    crlf = raw.count(b"\r\n")
    lone_cr = raw.count(b"\r") - crlf
    lone_lf = raw.count(b"\n") - crlf
    if sum(1 for _ in (crlf, lone_cr, lone_lf) if _ > 0) > 1:
        problems.append(f"mixed-line-endings CRLF={crlf} LF={lone_lf} CR={lone_cr}")
    # cp932→UTF-8 二重読換え (mojibake) の検出。
    # 不正なUTF-8としては素通りするため、逆変換で確認する。
    if not problems:
        try:
            back = text.encode("cp932")
            back.decode("utf-8")
        except (UnicodeEncodeError, UnicodeDecodeError):
            pass
        else:
            if back.decode("utf-8") != text:
                problems.append("mojibake-double-encoded")
    return problems


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print("usage: check-encoding.py <file...>", file=sys.stderr)
        return 2
    bad = 0
    for path in argv[1:]:
        problems = check(path)
        # Windowsコンソール(cp932)で例外にならないようASCII化して表示
        disp = path.encode("ascii", "backslashreplace").decode("ascii")
        detail = "; ".join(problems).encode("ascii", "backslashreplace").decode("ascii")
        if problems and problems != ["empty"]:
            bad += 1
            print(f"NG {disp}: {detail}")
        else:
            print(f"OK {disp}")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
