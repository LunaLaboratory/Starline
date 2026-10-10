# Notion Formula Engine — Research Report

**Agent:** not-09
**Date:** 2026-10-10
**Scope:** Publicly available information about Notion's Formula engine (Formulas 2.0)

---

## 1. Overview

Notion's Formula engine is a domain-specific language (DSL) embedded within Notion databases. It allows users to define computed properties that derive values from other properties, built-in operators, and a rich function library. The engine was substantially rewritten as **Formulas 2.0** (released September 2023), transitioning from a simple expression evaluator to a full programming-language-like environment with variables, dot notation, method chaining, list operations, and rich data type outputs.

### Key Characteristics

| Aspect | Detail |
|--------|--------|
| **Language type** | Custom DSL (domain-specific language) |
| **Version** | Formulas 2.0 (September 2023 rewrite) |
| **Execution model** | Eager, on-the-fly evaluation (not stored) |
| **Type system** | 7 data types: String, Number, Boolean, Date, Person, Page, List |
| **Output** | Single value per row; can output any data type |
| **Recalculation** | Real-time; recalculated on read and on dependency change |

---

## 2. Language Syntax

### 2.1 Basic Structure

A Notion formula is an expression that evaluates to a single value. Formulas are composed of:

- **Property references** — `prop("Property Name")`
- **Built-in operators** — `+`, `-`, `*`, `/`, `%`, `^`, `==`, `!=`, `>`, `>=`, `<`, `<=`, `and`/`&&`, `or`/`||`, `not`/`!`
- **Function calls** — `functionName(arg1, arg2, ...)`
- **Constants** — `true`, `false`, `empty()`
- **Variable bindings** — `let()` and `lets()`

### 2.2 Data Types

Notion formulas support **seven distinct data types**:

| Type | Description | Example |
|------|-------------|---------|
| **String** | Text content | `"hello"`, `prop("Title")` |
| **Number** | Numeric values | `42`, `3.14`, `prop("Price")` |
| **Boolean** | true/false | `prop("Checkbox")`, `true` |
| **Date** | Date objects (with time) | `now()`, `prop("Due Date")` |
| **Person** | User objects | `prop("Created By")`, `prop("Assignee")` |
| **Page** | Database page objects (from Relations) | `prop("Relation").first()` |
| **List** | Arrays of any type | `[1, 2, 3]`, `prop("Tags")` |

A formula can only return **one** data type. Type conversion is automatic for string concatenation (numbers, booleans, dates auto-convert to strings), but explicit conversion may be needed for other operations.

### 2.3 Operator Precedence

Operators follow standard mathematical precedence:

| Precedence | Operator | Description |
|------------|----------|-------------|
| 1 (highest) | `()` | Grouping |
| 2 | `^` | Exponentiation (right-associative) |
| 3 | `*`, `/`, `%` | Multiplication, division, modulo |
| 4 | `+`, `-` | Addition, subtraction |
| 5 | `==`, `!=`, `>`, `>=`, `<`, `<=` | Comparison |
| 6 | `not` / `!` | Logical NOT |
| 7 | `and` / `&&` | Logical AND |
| 8 (lowest) | `or` / `\|\|` | Logical OR |

Example: `2 ^ 2 ^ 3` evaluates as `2 ^ (2 ^ 3)` = `256` (right-associative exponentiation).

### 2.4 Ternary Operator

The ternary operator provides inline conditional logic:

```
condition ? valueIfTrue : valueIfFalse
```

This is equivalent to `if(condition, valueIfTrue, valueIfFalse)`.

Example:
```
prop("Status") == "Done" ? "Complete" : "Incomplete"
```

### 2.5 Variable Binding with `let()` and `lets()`

Formulas 2.0 introduced local variable support:

```javascript
// Single variable
let(radius, 4, round(pi() * radius ^ 2))

// Multiple variables
lets(a, "Hello", b, "world", a + " " + b)

// Real-world example
let(
  percentComplete,
  round(
    prop("Tasks").map(current.prop("Status"))
      .filter(current == "Done").length()
    / prop("Tasks").map(current.prop("Status")).length() * 100
  ),
  ifs(
    percentComplete == 100, "All complete",
    percentComplete > 0, "In progress",
    "Not started"
  )
)
```

### 2.6 Multi-line Editing and Comments

The Formulas 2.0 editor supports:
- **Multi-line formulas** with proper indentation
- **Comments** using `/* ... */` syntax
- **Tabs** for indentation

Example:
```
let(
  x,
  prop("Number") * 2,  // compute double
  /* now add tax */
  x * 1.1
)
```

---

## 3. Evaluation Engine

### 3.1 Execution Model

Notion formulas use an **eager, on-the-fly evaluation** model:

- **Formulas are not stored values** — they are expressions that are evaluated each time they are accessed
- **No "current value"** — unlike spreadsheet cells, Notion formulas don't have a stored result; they are re-evaluated on demand
- **Lazy per-row evaluation** — each row's formula is evaluated independently when that row is displayed

As stated in Notion community discussions: *"Formulas in Notion don't have a 'current value.' They're just instructions for how to display a property, and are always calculated on-the-fly."*

### 3.2 Evaluation Context

When a formula is evaluated, it has access to:

| Context | Access Method | Description |
|---------|---------------|-------------|
| **Current row properties** | `prop("Name")` | Any property in the same database |
| **Current list item** | `current` | Inside `map()`, `filter()`, `find()`, etc. |
| **Current index** | `index` | Inside `map()`, `find()`, etc. (0-based) |
| **Trigger page** | `Trigger page` | In automations only |
| **Variables** | User-defined via `let()`/`lets()` | Local scope |

### 3.3 Dot Notation and Method Chaining

Formulas 2.0 introduced **dot notation** for method chaining, similar to JavaScript:

```javascript
// These are equivalent:
prop("Tasks").length()
length(prop("Tasks"))

// Chaining example
prop("Tags").map(current.upper()).filter(current.length() > 3).join(", ")
```

Dot notation works on all data types — strings, numbers, dates, lists, persons, and pages all have type-specific methods.

### 3.4 Type Coercion Rules

The engine performs automatic type coercion in certain contexts:

| Context | Behavior |
|---------|----------|
| String concatenation (`+`) | Numbers, booleans, dates auto-convert to strings |
| Comparison operators (`>`, `<`, etc.) | Dates compare chronologically; booleans as 1/0 |
| `empty()` check | `0`, `""`, `[]`, `false` all return `true` |
| `toNumber()` | Parses text to number; dates to timestamp; booleans to 0/1 |

---

## 4. Function Library

### 4.1 Control Flow Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `if` | `if(condition, trueValue, falseValue)` | Conditional branching |
| `ifs` | `ifs(cond1, val1, cond2, val2, ..., default)` | Multi-branch conditional (else-if chain) |
| `empty` | `empty(value)` | Returns true if value is falsy (`0`, `""`, `[]`, `false`) |

### 4.2 Text Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `length` | `length(value)` | Length of string or list |
| `substring` | `substring(text, start, end?)` | Extract substring (end exclusive) |
| `contains` | `contains(text, search)` | True if search string is found |
| `test` | `test(text, regex)` | True if regex matches |
| `match` | `match(text, regex)` | All regex matches as list |
| `replace` | `replace(text, regex, replacement)` | Replace first match |
| `replaceAll` | `replaceAll(text, regex, replacement)` | Replace all matches |
| `lower` | `lower(text)` | Convert to lowercase |
| `upper` | `upper(text)` | Convert to uppercase |
| `repeat` | `repeat(text, count)` | Repeat text N times |
| `trim` | `trim(text)` | Remove leading/trailing whitespace |
| `padStart` | `padStart(text, length, pad?)` | Pad from start |
| `padEnd` | `padEnd(text, length, pad?)` | Pad from end |
| `link` | `link(label, url)` | Create hyperlink |
| `style` | `style(text, ...styles)` | Apply formatting (b, u, i, c, s, colors) |
| `unstyle` | `unstyle(text, ...styles?)` | Remove formatting |
| `format` | `format(value)` | Convert any value to string |
| `split` | `split(text, separator)` | Split string to list |

### 4.3 Math Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `add` | `add(a, b)` | Addition (or string concat) |
| `subtract` | `subtract(a, b)` | Subtraction |
| `multiply` | `multiply(a, b)` | Multiplication |
| `divide` | `divide(a, b)` | Division |
| `mod` | `mod(a, b)` | Modulo/remainder |
| `pow` | `pow(base, exp)` | Exponentiation |
| `min` | `min(...values)` | Minimum value |
| `max` | `max(...values)` | Maximum value |
| `sum` | `sum(...values)` | Sum of values or lists |
| `mean` | `mean(...values)` | Arithmetic mean/average |
| `median` | `median(...values)` | Median value |
| `abs` | `abs(number)` | Absolute value |
| `round` | `round(number, digits?)` | Round to integer or decimal places |
| `ceil` | `ceil(number)` | Ceiling |
| `floor` | `floor(number)` | Floor |
| `sqrt` | `sqrt(number)` | Square root |
| `cbrt` | `cbrt(number)` | Cube root |
| `exp` | `exp(number)` | e^x |
| `ln` | `ln(number)` | Natural logarithm |
| `log10` | `log10(number)` | Base-10 logarithm |
| `log2` | `log2(number)` | Base-2 logarithm |
| `sign` | `sign(number)` | 1, -1, or 0 |
| `pi` | `pi()` | Pi constant |
| `e` | `e()` | Euler's number constant |
| `toNumber` | `toNumber(value)` | Parse number from any type |

### 4.4 Date Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `now` | `now()` | Current date and time |
| `today` | `today()` | Current date (no time) |
| `minute` | `minute(date)` | Minute (0-59) |
| `hour` | `hour(date)` | Hour (0-23) |
| `day` | `day(date)` | Day of week (1=Mon, 7=Sun) |
| `date` | `date(date)` | Day of month (1-31) |
| `week` | `week(date)` | ISO week number (1-53) |
| `month` | `month(date)` | Month (1-12) |
| `year` | `year(date)` | Year |
| `dateAdd` | `dateAdd(date, amount, unit)` | Add time to date |
| `dateSubtract` | `dateSubtract(date, amount, unit)` | Subtract time from date |
| `dateBetween` | `dateBetween(date1, date2, unit)` | Difference between dates |
| `dateRange` | `dateRange(start, end)` | Create date range |
| `dateStart` | `dateStart(range)` | Start of date range |
| `dateEnd` | `dateEnd(range)` | End of date range |
| `timestamp` | `timestamp(date)` | Unix timestamp (ms) |
| `fromTimestamp` | `fromTimestamp(ts)` | Date from Unix timestamp |
| `formatDate` | `formatDate(date, format)` | Format date with pattern |
| `parseDate` | `parseDate(string)` | Parse ISO 8601 date string |

**Date units:** `"years"`, `"quarters"`, `"months"`, `"weeks"`, `"days"`, `"hours"`, `"minutes"`

**Format patterns:** `YYYY` (year), `MM` (month), `DD` (day), `h` (hour), `mm` (minute)

### 4.5 List Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `at` | `at(list, index)` | Value at index |
| `first` | `first(list)` | First item |
| `last` | `last(list)` | Last item |
| `slice` | `slice(list, start, end?)` | Sublist |
| `concat` | `concat(list1, list2, ...)` | Concatenate lists |
| `sort` | `sort(list)` | Sort list |
| `reverse` | `reverse(list)` | Reverse list |
| `join` | `join(list, separator)` | Join list into string |
| `unique` | `unique(list)` | Deduplicate list |
| `includes` | `includes(list, value)` | True if value in list |
| `flat` | `flat(listOfLists)` | Flatten one level |
| `find` | `find(list, condition)` | First item matching condition |
| `findIndex` | `findIndex(list, condition)` | Index of first match (-1 if none) |
| `filter` | `filter(list, condition)` | Items matching condition |
| `some` | `some(list, condition)` | True if any item matches |
| `every` | `every(list, condition)` | True if all items match |
| `map` | `map(list, expression)` | Transform each item |
| `count` | `count(list, condition?)` | Count items (optionally matching) |
| `splice` | `splice(list, start, deleteCount, ...items)` | Modify list in place |

### 4.6 Person/Page Functions

| Function | Signature | Description |
|----------|-----------|-------------|
| `name` | `name(person)` | Person's display name |
| `email` | `email(person)` | Person's email address |
| `id` | `id(page?)` | Page ID (or current page's ID) |
| `formatNumber` | `formatNumber(num, format, decimals?)` | Format number (currency, etc.) |

### 4.7 Logical Operators (as functions)

| Operator | Function Form | Symbol Form |
|----------|--------------|-------------|
| AND | `and(a, b)` | `a && b` or `a and b` |
| OR | `or(a, b)` | `a \|\| b` or `a or b` |
| NOT | `not(a)` | `!a` or `not a` |
| Equal | `equal(a, b)` | `a == b` |
| Unequal | `unequal(a, b)` | `a != b` |

---

## 5. Property References

### 5.1 Basic Property Access

Properties are accessed via the `prop()` function:

```javascript
prop("Title")        // Text property
prop("Price")        // Number property
prop("Due Date")     // Date property
prop("Assignee")     // Person property
prop("Tasks")        // Relation property (returns list of pages)
prop("Tags")         // Multi-select (returns list of strings)
```

In the Formulas 2.0 editor, property references are displayed as **tokens** (e.g., the property name appears as a chip/badge) rather than the raw `prop("Name")` syntax. However, the underlying representation still uses `prop()`.

### 5.2 Cross-Database Property Access

Formulas 2.0 enables accessing properties in **related databases** without needing a rollup:

```javascript
// Access a property on related pages
prop("Tasks").map(current.prop("Status"))

// Filter related pages by their properties
prop("Tasks").filter(current.prop("Status") !== "Done")

// Chain deeper
prop("Project").first().prop("Owner").email()
```

This is done through **relation properties** that return **lists of page objects**, which can then be traversed using dot notation.

### 5.3 Property Type Mapping

| Property Type | Formula Return Type | Example |
|---------------|-------------------|---------|
| Title | Text (String) | `prop("Title")` |
| Text | Text (String) | `prop("Text")` |
| Select | Text (String) | `prop("Priority")` |
| Multi-Select | Text List | `prop("Tags")` |
| Checkbox | Boolean | `prop("Done")` |
| Email/URL/Phone | Text (String) | `prop("Email")` |
| Unique ID | Text (String) | `prop("Task ID")` |
| Person | Person List | `prop("Assignee")` |
| Created By / Edited By | Person | `prop("Created By")` |
| Date / Created Time / Edited Time | Date | `prop("Due Date")` |
| Number | Number | `prop("Price")` |
| Relation | Page List | `prop("Tasks")` |
| Rollup | Depends on config | `prop("Total")` |

### 5.4 Built-in Property References

Some properties are always available without being explicitly defined:

| Reference | Description |
|-----------|-------------|
| `prop("Created Time")` | Page creation timestamp |
| `prop("Last Edited Time")` | Last modification timestamp |
| `prop("Created By")` | User who created the page |
| `prop("Last Edited By")` | User who last edited |
| `id()` | Current page's ID |

---

## 6. Recalculation Strategy

### 6.1 On-The-Fly Evaluation

Notion formulas are **always calculated on-the-fly**. There is no stored computed value:

- When a database view is rendered, each row's formula is evaluated in that row's context
- When a formula is opened in the editor, a **live preview** shows the result for the currently selected page
- When underlying data changes, the formula result updates automatically in the next render

### 6.2 Recalculation Behavior

The recalculation strategy can be characterized as:

| Scenario | Behavior |
|----------|----------|
| **Page opened** | Formula evaluated for that page |
| **Property edited** | All formulas depending on that property re-evaluate |
| **Database view loaded** | All visible rows' formulas evaluated |
| **Cross-page dependencies** | Formula re-evaluates when any referenced property changes |
| **now() and today()** | Re-evaluate each time the formula is accessed (time-dependent) |

### 6.3 Important Recalculation Limitations

Despite being "on-the-fly," there are nuances:

1. **Not truly real-time in all contexts**: Some community members report that formulas may not update until a page is opened or edited, particularly for formulas involving `now()` or cross-database references. The displayed value may be cached until the page is re-rendered.

2. **Circular dependency prevention**: Notion detects circular references (e.g., Formula A references Formula B which references Formula A) and prevents infinite loops, showing an error instead.

3. **Performance-based caching**: For large databases, Notion may cache intermediate results and only re-evaluate when dependencies change, rather than re-computing everything on every render.

### 6.4 Comparison with Spreadsheets

| Aspect | Notion Formulas | Spreadsheet Formulas |
|--------|----------------|---------------------|
| Storage | Not stored; computed on read | Stored in cell; updated on change |
| Dependency tracking | Implicit (via `prop()` references) | Explicit cell references |
| Recalculation trigger | On read/access | On dependency change |
| Scope | Per-database-row | Per-cell |
| Cross-sheet access | Via relations | Via sheet references |

---

## 7. Performance Considerations

### 7.1 Formula Complexity Factors

Several factors affect formula evaluation performance:

| Factor | Impact |
|--------|--------|
| **Relation traversal** | Accessing `prop("Relation").map(...)` requires loading related pages |
| **List operations** | `map()`, `filter()`, `find()` iterate over entire lists |
| **Nested relations** | Multi-level relation traversal compounds cost |
| **Regular expressions** | Complex regex patterns can be expensive |
| **Database size** | Larger databases mean more rows to evaluate |
| **Formula length** | More complex expressions take longer to parse and evaluate |

### 7.2 Performance: Formulas vs. Rollups

Notion's engineering team has stated that **Formulas 2.0 can be more performant than Rollups** in certain scenarios. This is because:

- Formulas are evaluated on-demand (only when displayed)
- Rollups are pre-computed and stored, requiring maintenance on every change
- Formulas can combine multiple operations in a single expression, reducing the number of stored properties needed

### 7.3 Optimization Patterns

Based on community knowledge and documentation:

1. **Use `let()` to avoid repeated computation**:
   ```javascript
   // Bad: computes map/filter twice
   prop("Tasks").map(current.prop("Status")).filter(current == "Done").length()
   / prop("Tasks").map(current.prop("Status")).length()

   // Good: compute once, reuse
   let(
     statuses, prop("Tasks").map(current.prop("Status")),
     statuses.filter(current == "Done").length() / statuses.length()
   )
   ```

2. **Limit relation traversal depth** — each level of relation access requires additional lookups

3. **Use `filter()` before `map()`** when possible — reduces the number of items to transform

4. **Avoid unnecessary `now()` calls** — time-dependent formulas cannot be cached as effectively

5. **Use `find()` instead of `filter().first()`** when you only need the first match — short-circuits evaluation

### 7.4 Editor Performance Features

The Formulas 2.0 editor includes features that help with performance awareness:

- **Live preview** shows results for the currently selected page
- **Type checking** highlights errors in real-time
- **"Show types" toggle** reveals the output type of each expression
- **Error highlighting** with actionable messages

---

## 8. Error Handling

### 8.1 Common Error Types

| Error | Cause | Solution |
|-------|-------|----------|
| Type mismatch | Operation on incompatible types | Use `format()`, `toNumber()`, etc. |
| Missing property | `prop("Name")` where Name doesn't exist | Check property name spelling |
| Circular dependency | Formula references itself (directly or indirectly) | Remove circular reference |
| Division by zero | `divide(x, 0)` | Add conditional check |
| Empty list access | `first([])` or `at([], 0)` | Check `empty()` or `length()` first |
| Regex invalid | Malformed regex pattern | Validate regex syntax |

### 8.2 Editor Error Detection

The Formulas 2.0 editor provides:
- **Real-time type checking** as you type
- **Inline error highlighting** with descriptions
- **Missing argument detection** — shows what the formula expects
- **Notion AI integration** — can help fix errors and handle edge cases

---

## 9. Architecture Summary

```
+--------------------------------------------------+
|                  Formula Editor                    |
|  (Multi-line, type checking, live preview, AI)   |
+--------------------------------------------------+
                        |
                        v
+--------------------------------------------------+
|                 Parser / Lexer                    |
|  Tokenizes formula expression, validates syntax  |
+--------------------------------------------------+
                        |
                        v
+--------------------------------------------------+
|              Expression Evaluator                 |
|  - Resolves prop() references                    |
|  - Evaluates operators with correct precedence    |
|  - Executes function calls                       |
|  - Manages variable scope (let/lets)             |
|  - Handles type coercion                         |
+--------------------------------------------------+
                        |
                        v
+--------------------------------------------------+
|              Data Access Layer                    |
|  - Loads property values for current row         |
|  - Resolves relation traversals                  |
|  - Fetches person/page metadata                 |
+--------------------------------------------------+
                        |
                        v
+--------------------------------------------------+
|              Output Renderer                      |
|  - Formats result based on data type            |
|  - Applies styling (style(), link(), etc.)       |
|  - Returns to database view / property           |
+--------------------------------------------------+
```

---

## 10. References and Sources

### Official Documentation
1. **Notion Help: Intro to Formulas** — https://www.notion.com/help/formulas
2. **Notion Help: Formula Syntax & Functions** — https://www.notion.com/help/formula-syntax
3. **Notion Help: Formulas 2.0 Changes** — https://www.notion.com/help/guides/new-formulas-whats-changed
4. **Notion Help: Write Formulas Guide** — https://www.notion.com/help/guides/write-formulas-that-extend-capabilities-of-databases
5. **Notion Help: Common Formula Errors** — https://www.notion.com/help/common-formula-errors

### Community Resources
6. **Thomas Frank — Notion Formula Cheat Sheet** — https://thomasjfrank.com/notion-formula-cheat-sheet/
7. **Thomas Frank — Complete Formula Reference** — https://thomasjfrank.com/formulas/notion-formula-reference/
8. **Notion Formulas 2.0 Deep Dive** — https://21notion.com/en/blog/notion-formula-2-deep-dive
9. **Everything New in Notion Formulas 2.0** — https://notionmastery.com/everything-new-in-notion-formulas-2-0/

### Discussion
10. **Reddit: Formulas 2.0 Announcement** — https://www.reddit.com/r/Notion/comments/16cm63c/notion_formulas_20_is_here/
11. **Notion Community: Recalculation Behavior** — Community discussions on formula update timing
12. **NotionApps Community: Recalculate Rollout** — https://community.notionapps.com/t/3-oct-2026-scheduling-date-sync-holds-and-the-recalculate-rollout/965

---

## 11. Key Findings Summary

1. **Notion's formula language is a full DSL** with variables, conditionals, loops (via list functions), and type coercion — not just a simple expression evaluator.

2. **Formulas are evaluated on-the-fly** — they are expressions, not stored values. Each access triggers re-evaluation in the current row's context.

3. **The function library is extensive** (70+ functions) covering text, math, dates, lists, and person/page operations.

4. **Property references use `prop("Name")`** and support cross-database traversal via relations, enabling complex data aggregation without rollups.

5. **Recalculation is dependency-aware** — formulas re-evaluate when referenced properties change, though `now()` and some cross-database references may have caching nuances.

6. **Performance is generally good** for typical use cases, but deeply nested relation traversals and large list operations can be expensive. The `let()` function helps avoid redundant computation.

7. **Notion has not publicly disclosed internal implementation details** (parser architecture, AST representation, caching strategy). The above analysis is inferred from observed behavior and documentation.

---

*Report compiled from publicly available sources. Notion's internal implementation details are proprietary; this report documents only what is observable through the public product and documentation.*
