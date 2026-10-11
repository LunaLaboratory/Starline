# Examples

Two files show what a rule and a target look like, and what happens with a
rule that does not fit the subset.

```sh
# Build the tool first.
go build -o bin/semgrepclean ./cmd/semgrepclean

# Scan one file, text output.
./bin/semgrepclean --text --rules examples/rules/command-injection.yaml examples/src

# Scan the whole tree, JSON output.
./bin/semgrepclean --rules examples/rules/command-injection.yaml examples

# Restrict the targets from the command line as well.
./bin/semgrepclean --text \
  --include '**/*.py' --exclude '**/shell_demo.py' \
  --rules examples/rules/command-injection.yaml examples

# A rule that does not fit the subset: the loader names the file, the line
# and the field.
./bin/semgrepclean --rules examples/rules/not-a-rule.yaml examples/src
```

The exit code is 1 when there are findings, 0 when there are none, and 2 when
the scan could not run at all.

## Files

| File | What it is |
| --- | --- |
| `rules/command-injection.yaml` | four rules over the pattern language |
| `rules/not-a-rule.yaml` | a rule file that the loader refuses, on purpose |
| `src/shell_demo.py` | the target both of them are run against |
