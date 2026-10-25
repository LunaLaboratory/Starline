// Command semgrepclean scans a Python-like source tree with rules written in
// the pattern language of the pattern package.
//
// Usage:
//
//	semgrepclean --rules FILE [FILE...] [TARGET...]
//
// The targets default to the current directory. Each --rules flag names a rule
// file; it may be repeated. The output is JSON by default, and text with
// --text.
//
// Exit codes: 0 nothing to report, 1 at least one finding, 2 nothing was found
// and something failed, so the run cannot be read as "clean".
package main

import (
	"flag"
	"fmt"
	"io"
	"os"
	"strings"

	"lunalabs.projects/software/oss5/semgrepclean/internal/report"
	"lunalabs.projects/software/oss5/semgrepclean/internal/rule"
	"lunalabs.projects/software/oss5/semgrepclean/internal/scan"
)

// version is the release this tool reports. It is a date, because the tool is
// young and a semantic number would promise more than it keeps.
const version = "0.1.0 (2026-10)"

type stringList []string

func (s *stringList) String() string { return strings.Join(*s, ",") }

func (s *stringList) Set(v string) error {
	*s = append(*s, v)
	return nil
}

const (
	exitOK       = 0
	exitFindings = 1
	exitError    = 2
)

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))
}

func run(args []string, stdout, stderr io.Writer) int {
	fs := flag.NewFlagSet("semgrepclean", flag.ContinueOnError)
	fs.SetOutput(stderr)
	var ruleFiles stringList
	var includes, excludes stringList
	var textOut, showVersion, showHelp bool
	var maxSize int64
	fs.Var(&ruleFiles, "rules", "a rule file to load; repeatable")
	fs.Var(&includes, "include", "a glob of paths to scan; repeatable")
	fs.Var(&excludes, "exclude", "a glob of paths to skip; repeatable")
	fs.BoolVar(&textOut, "text", false, "write text instead of JSON")
	fs.BoolVar(&showVersion, "version", false, "print the version and exit")
	fs.BoolVar(&showHelp, "help", false, "print the usage and exit")
	fs.Int64Var(&maxSize, "max-file-size", 0, "skip files larger than this many bytes; 0 means no limit")
	if err := fs.Parse(args); err != nil {
		return exitError
	}
	if showHelp {
		fs.Usage()
		return exitOK
	}
	if showVersion {
		fmt.Fprintf(stdout, "semgrepclean %s\n", version)
		return exitOK
	}
	if len(ruleFiles) == 0 {
		fmt.Fprintln(stderr, "semgrepclean: at least one --rules FILE is required")
		fs.Usage()
		return exitError
	}
	compiled, err := loadRules(ruleFiles)
	if err != nil {
		fmt.Fprintf(stderr, "semgrepclean: %s\n", err)
		return exitError
	}
	targets := fs.Args()
	if len(targets) == 0 {
		targets = []string{"."}
	}
	opts := scan.Options{
		Rules:       compiled,
		Include:     includes,
		Exclude:     excludes,
		MaxFileSize: maxSize,
	}
	found, errs := scan.Expand(targets, opts)
	res := scan.Scan(opts, found)
	res.Errors = append(res.Errors, errs...)
	res.Sort()

	var werr error
	if textOut {
		werr = report.WriteText(stdout, res)
	} else {
		werr = report.WriteJSON(stdout, res)
	}
	if werr != nil {
		fmt.Fprintf(stderr, "semgrepclean: %s\n", werr)
		return exitError
	}
	// The exit code is the contract with a build:
	//
	//   0  nothing to report,
	//   1  at least one finding,
	//   2  nothing was found and something failed, so the run cannot be
	//      read as "clean".
	if len(res.Findings) == 0 && len(res.Errors) > 0 {
		return exitError
	}
	if res.Count() > 0 {
		return exitFindings
	}
	return exitOK
}

// loadRules reads and compiles every rule file, in the order they were named.
func loadRules(files []string) ([]*rule.Compiled, error) {
	var out []*rule.Compiled
	for _, path := range files {
		src, err := os.ReadFile(path)
		if err != nil {
			return nil, err
		}
		compiled, err := rule.LoadAndCompile(path, string(src))
		if err != nil {
			return nil, err
		}
		out = append(out, compiled...)
	}
	return out, nil
}
