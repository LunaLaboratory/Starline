package scan

import (
	"strings"
)

// MatchGlob reports whether pattern matches rel. The two are compared as
// slash separated paths, whatever the separator of the platform, because a
// rule file is written once and run on every machine.
//
// The syntax is a small, deliberate subset of gitignore:
//
//	"*"       matches anything except a slash,
//	"**"      matches anything, slashes included,
//	"?"       matches one byte except a slash,
//	"[abc]"   matches one byte of the set; no ranges, no negation,
//	"/a/b"    is anchored at the root of the scanned tree,
//	"a/"      matches a directory and everything under it.
//
// A pattern without a slash matches the last element of the path only, so
// "*.py" matches "src/x.py" and "test_*.py" matches "a/test_x.py". That is the
// rule that keeps the common rule file short.
func MatchGlob(pattern, rel string) bool {
	rel = strings.TrimPrefix(toSlash(rel), "./")
	pattern = toSlash(pattern)
	if pattern == "" {
		return false
	}
	pattern = strings.TrimPrefix(pattern, "./")
	if pattern == "" || pattern == "/" {
		// A bare "/" names no file at all.
		return false
	}
	if strings.HasSuffix(pattern, "/") {
		// "src/" means the directory and everything under it.
		pattern += "**"
	}
	pattern = strings.TrimPrefix(pattern, "/")
	if pattern == "" {
		return false
	}
	if !hasSlash(pattern) {
		base := rel
		if i := strings.LastIndexByte(rel, '/'); i >= 0 {
			base = rel[i+1:]
		}
		return matchHere(pattern, base)
	}
	return matchHere(pattern, rel)
}

// matchHere matches pattern against s, character by character, recursing on
// the wildcards.
func matchHere(pattern, s string) bool {
	for len(pattern) > 0 {
		switch pattern[0] {
		case '*':
			if len(pattern) > 1 && pattern[1] == '*' {
				// A "**" runs over slashes too. A trailing "**" matches the
				// rest of the path, empty included.
				rest := strings.TrimPrefix(pattern[2:], "/")
				if rest == "" {
					return true
				}
				for i := 0; i <= len(s); i++ {
					if matchHere(rest, s[i:]) {
						return true
					}
				}
				return false
			}
			// A single "*" stops at a slash.
			for i := 0; i <= len(s); i++ {
				if matchHere(pattern[1:], s[i:]) {
					return true
				}
				if i < len(s) && s[i] == '/' {
					break
				}
			}
			return false
		case '?':
			if len(s) == 0 || s[0] == '/' {
				return false
			}
			pattern, s = pattern[1:], s[1:]
		case '[':
			end := strings.IndexByte(pattern, ']')
			if end < 0 {
				// An unterminated set is a literal '['.
				return len(s) > 0 && s[0] == '[' && matchHere(pattern[1:], s[1:])
			}
			if len(s) == 0 || !inSet(pattern[1:end], s[0]) {
				return false
			}
			pattern, s = pattern[end+1:], s[1:]
		default:
			if len(s) == 0 || s[0] != pattern[0] {
				return false
			}
			pattern, s = pattern[1:], s[1:]
		}
	}
	return len(s) == 0
}

// inSet reports whether c is one of the bytes of set, which holds no ranges.
func inSet(set string, c byte) bool {
	for i := 0; i < len(set); i++ {
		if set[i] == c {
			return true
		}
	}
	return false
}

func hasSlash(s string) bool { return strings.IndexByte(s, '/') >= 0 }

// toSlash normalises the separators of the platform.
func toSlash(p string) string { return strings.ReplaceAll(p, "\\", "/") }
