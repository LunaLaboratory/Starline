package lex

import (
	"strings"
	"testing"
)

// render turns a token stream into a stable string for comparisons.
func render(toks []Token) string {
	var parts []string
	for _, t := range toks {
		switch t.Kind {
		case EOF:
			parts = append(parts, "EOF")
		case Newline:
			parts = append(parts, "NL")
		case Indent:
			parts = append(parts, "IND")
		case Dedent:
			parts = append(parts, "DED")
		case Name:
			parts = append(parts, "name:"+t.Text)
		case Number:
			parts = append(parts, "num:"+t.Text)
		case String:
			parts = append(parts, "str:"+t.Text)
		case Op:
			parts = append(parts, "op:"+t.Text)
		}
	}
	return strings.Join(parts, " ")
}

func mustLex(t *testing.T, src string) []Token {
	t.Helper()
	res := Lex(src)
	if res.Failed() {
		t.Fatalf("lex(%q) failed: %s", src, res.Errors[0])
	}
	return res.Tokens
}

func TestLexFlat(t *testing.T) {
	toks := mustLex(t, "x = 1")
	if got := render(toks); got != "name:x op:= num:1 NL EOF" {
		t.Fatalf("got %s", got)
	}
}

func TestLexBlocks(t *testing.T) {
	src := "def f(a):\n" +
		"    if a:\n" +
		"        return 1\n" +
		"    return 2\n" +
		"f(1)\n"
	toks := mustLex(t, src)
	want := "name:def name:f op:( name:a op:) op:: NL IND" +
		" name:if name:a op:: NL IND" +
		" name:return num:1 NL DED" +
		" name:return num:2 NL DED" +
		" name:f op:( num:1 op:) NL EOF"
	if got := render(toks); got != want {
		t.Fatalf("got\n%s\nwant\n%s", got, want)
	}
}

func TestLexIndentDedentPosition(t *testing.T) {
	// The INDENT and DEDENT tokens must sit on the line they belong to, so a
	// finding that starts on the first statement of a block reports that line.
	src := "if x:\n    y = 1\n"
	toks := mustLex(t, src)
	var indLine, dedLine int
	for _, tk := range toks {
		switch tk.Kind {
		case Indent:
			indLine = tk.Line
		case Dedent:
			dedLine = tk.Line
		}
	}
	// INDENT is emitted before the first token of the indented line, so it
	// carries that line; DEDENT is emitted when the outer level comes back.
	if indLine != 2 {
		t.Errorf("INDENT line = %d, want 2", indLine)
	}
	if dedLine != 3 {
		t.Errorf("DEDENT line = %d, want 3 (line after the block)", dedLine)
	}
}

func TestLexBracketsSuppressNewlines(t *testing.T) {
	src := "call(a,\n     b,\n     c)\nnext\n"
	toks := mustLex(t, src)
	if got := render(toks); got != "name:call op:( name:a op:, name:b op:, name:c op:) NL name:next NL EOF" {
		t.Fatalf("got %s", got)
	}
	for _, tk := range toks {
		if tk.Kind == Indent || tk.Kind == Dedent {
			t.Fatalf("unexpected block token inside brackets: %v", tk)
		}
	}
}

func TestLexSkipsBlankAndCommentLines(t *testing.T) {
	src := "a = 1\n" +
		"\n" +
		"   \n" +
		"# a comment\n" +
		"    # an indented comment\n" +
		"b = 2\n"
	toks := mustLex(t, src)
	if got := render(toks); got != "name:a op:= num:1 NL name:b op:= num:2 NL EOF" {
		t.Fatalf("got %s", got)
	}
}

func TestLexSkipsNothingButCommentsAfterCode(t *testing.T) {
	// A comment after code still ends the line with a NEWLINE token.
	toks := mustLex(t, "a = 1  # trailing\nb = 2\n")
	if got := render(toks); got != "name:a op:= num:1 NL name:b op:= num:2 NL EOF" {
		t.Fatalf("got %s", got)
	}
}

func TestLexLineContinuation(t *testing.T) {
	src := "total = 1 + \\\n    2\n"
	toks := mustLex(t, src)
	if got := render(toks); got != "name:total op:= num:1 op:+ num:2 NL EOF" {
		t.Fatalf("got %s", got)
	}
	last := toks[len(toks)-2]
	if last.Kind != Newline {
		t.Fatalf("last token before EOF is %v", last.Kind)
	}
	if last.Line != 2 {
		t.Errorf("closing NEWLINE line = %d, want 2", last.Line)
	}
}

func TestLexSemicolonSeparatesStatements(t *testing.T) {
	toks := mustLex(t, "a = 1; b = 2\n")
	if got := render(toks); got != "name:a op:= num:1 op:; name:b op:= num:2 NL EOF" {
		t.Fatalf("got %s", got)
	}
}

func TestLexNumbers(t *testing.T) {
	cases := map[string]string{
		"0": "0", "10": "10", "1_000": "1_000", "1.5": "1.5", "1.": "1.",
		"1e10": "1e10", "1E-10": "1E-10", "0x1f": "0x1f", "0o17": "0o17",
		"0b101": "0b101", ".5": ".5", "1.5e-3": "1.5e-3",
	}
	for src, want := range cases {
		toks := mustLex(t, src)
		if len(toks) != 3 || toks[0].Kind != Number || toks[0].Text != want {
			t.Errorf("lex(%q) = %s, want number %q", src, render(toks), want)
		}
	}
}

func TestLexNamesAndMetaVars(t *testing.T) {
	src := "foo _bar $x $abc a1"
	toks := mustLex(t, src)
	want := []string{"name:foo", "name:_bar", "name:$x", "name:$abc", "name:a1"}
	for i, w := range want {
		if got := toks[i].Kind.String() + ":" + toks[i].Text; got != w {
			t.Errorf("tok %d = %s, want %s", i, got, w)
		}
	}
}

func TestLexStrings(t *testing.T) {
	cases := []struct{ src, want string }{
		{`'abc'`, "abc"},
		{`"abc"`, "abc"},
		{`'a\'b'`, "a'b"},
		{`"line\nnext"`, "line\nnext"},
		{`"tab\there"`, "tab\there"},
		{`"hex\x41"`, "hexA"},
		{`r"raw\n"`, `raw\n`},
		{`b'bytes'`, "bytes"},
		{`f"ls {d}"`, "ls {d}"},
		{`""`, ""},
		{"'''triple\nquoted'''", "triple\nquoted"},
		{`"\u00e9"`, "\u00e9"},
	}
	for _, c := range cases {
		toks := mustLex(t, c.src)
		if len(toks) != 3 {
			t.Errorf("lex(%q) produced %d tokens: %s", c.src, len(toks), render(toks))
			continue
		}
		first := toks[0]
		if first.Kind != String || first.Text != c.want {
			t.Errorf("lex(%q) = %q, want %q", c.src, first.Text, c.want)
		}
		if first.Raw == "" {
			t.Errorf("lex(%q): Raw is empty", c.src)
		}
	}
}

func TestLexPositions(t *testing.T) {
	//            12345
	src := "foo = bar\nquux(1)\n"
	toks := mustLex(t, src)
	type want struct {
		text string
		line int
		col  int
	}
	wants := []want{
		{"foo", 1, 1},
		{"=", 1, 5},
		{"bar", 1, 7},
		{"quux", 2, 1},
		{"(", 2, 5},
		{"1", 2, 6},
	}
	for i, w := range wants {
		// A NEWLINE token sits between the two lines.
		j := i
		if i > 2 {
			j = i + 1
		}
		if toks[j].Text != w.text {
			t.Fatalf("tok %d = %q, want %q", j, toks[j].Text, w.text)
		}
		if toks[j].Line != w.line || toks[j].Col != w.col {
			t.Errorf("tok %d (%q) at %d:%d, want %d:%d", j, w.text, toks[j].Line, toks[j].Col, w.line, w.col)
		}
	}
}

func TestLexOperators(t *testing.T) {
	toks := mustLex(t, "**= //= ... == != <= >= -> := << >> ** // += -= @= |=")
	want := []string{"**=", "//=", "...", "==", "!=", "<=", ">=", "->", ":=", "<<", ">>", "**", "//", "+=", "-=", "@=", "|="}
	for i, w := range want {
		if toks[i].Kind != Op || toks[i].Text != w {
			t.Errorf("op %d = %s:%s, want %q", i, toks[i].Kind, toks[i].Text, w)
		}
	}
}

func TestLexEllipsisIsOneToken(t *testing.T) {
	toks := mustLex(t, "f(...)")
	if got := render(toks); got != "name:f op:( op:... op:) NL EOF" {
		t.Fatalf("got %s", got)
	}
	if toks[2].Text != "..." || toks[2].Kind != Op {
		t.Fatalf("got %v", toks[2])
	}
}

func TestLexErrorUnterminatedString(t *testing.T) {
	res := Lex("x = 'abc\n")
	if !res.Failed() {
		t.Fatal("expected a failure")
	}
	e := res.Errors[0]
	if e.Line != 1 || e.Msg == "" {
		t.Fatalf("got %v", e)
	}
	if e.Error() == "" || strings.ContainsAny(e.Error(), "\n") {
		t.Errorf("Error() is not one ASCII line: %q", e.Error())
	}
}

func TestLexErrorUnexpectedCharacter(t *testing.T) {
	res := Lex("x = 1\ny = ?\n")
	if !res.Failed() {
		t.Fatal("expected a failure")
	}
	e := res.Errors[0]
	if e.Line != 2 {
		t.Errorf("line = %d, want 2 (%v)", e.Line, e)
	}
	if e.Col != 5 {
		t.Errorf("col = %d, want 5 (%v)", e.Col, e)
	}
}

func TestLexErrorUnclosedBracket(t *testing.T) {
	res := Lex("call(1, 2\n")
	if !res.Failed() {
		t.Fatal("expected a failure")
	}
	if !strings.Contains(res.Errors[0].Msg, "unclosed bracket") {
		t.Errorf("msg = %q", res.Errors[0].Msg)
	}
	if res.Tokens[len(res.Tokens)-1].Kind != EOF {
		t.Error("the token stream must still end with EOF")
	}
}

func TestLexErrorInconsistentIndent(t *testing.T) {
	src := "def f():\n    a = 1\n  b = 2\n"
	res := Lex(src)
	if !res.Failed() {
		t.Fatal("expected a failure")
	}
	e := res.Errors[0]
	if e.Line != 3 || !strings.Contains(e.Msg, "indentation") {
		t.Fatalf("got %v", e)
	}
}

func TestLexMetaVarWithoutName(t *testing.T) {
	res := Lex("x = $ 1\n")
	if !res.Failed() {
		t.Fatal("expected a failure")
	}
	if !strings.Contains(res.Errors[0].Msg, "'$'") {
		t.Errorf("msg = %q", res.Errors[0].Msg)
	}
}

func TestLexTabsExpandToEight(t *testing.T) {
	src := "if x:\n\tif y:\n\t\tpass\n"
	toks := mustLex(t, src)
	indents := 0
	for _, tk := range toks {
		if tk.Kind == Indent {
			indents++
		}
	}
	if indents != 2 {
		t.Errorf("indents = %d, want 2", indents)
	}
}

func TestLexEmptyInput(t *testing.T) {
	toks := mustLex(t, "")
	if len(toks) != 1 || toks[0].Kind != EOF {
		t.Fatalf("got %s", render(toks))
	}
}

func TestLexImplicitStringConcatenation(t *testing.T) {
	// The lexer reports one token per literal; joining them is the parser's job.
	toks := mustLex(t, `'a' 'b' 'c'`)
	want := []string{"str:a", "str:b", "str:c"}
	for i, w := range want {
		if got := "str:" + toks[i].Text; got != w || toks[i].Kind != String {
			t.Errorf("tok %d = %s, want %s", i, got, w)
		}
	}
	if toks[3].Kind != Newline {
		t.Errorf("tok 3 = %s, want a newline", toks[3].Kind)
	}
}

func TestLexCRLF(t *testing.T) {
	src := "a = 1\r\nb = 2\r\n"
	toks := mustLex(t, src)
	if got := render(toks); got != "name:a op:= num:1 NL name:b op:= num:2 NL EOF" {
		t.Fatalf("got %s", got)
	}
	if toks[0].Line != 1 || toks[4].Line != 2 {
		t.Errorf("lines drifted: %d %d", toks[0].Line, toks[4].Line)
	}
}
