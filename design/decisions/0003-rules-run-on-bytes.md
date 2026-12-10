# 0003: the rules run on bytes

6 December 2026.

## Context

Mobile Detect runs each rule as PCRE `#pattern#is` on bytes, in PHP's C locale. Six patterns carry a
negative lookahead, three use `$`, and the User-Agent is cut at 500 bytes after it is trimmed.

## Decision

- Every pattern is kept as written, prefixed with `(?is-u)` for the Rust `regex` crate on bytes: that is
  PCRE's case-insensitive, dot-all, ASCII-class mode.
- `$` becomes `(?:\n\z|\z)`: PCRE's `$` also matches before a final newline, and the 500-byte cut can leave
  one (`headers.json#ua-cut-ends-in-lf-opera`).
- The five lookaheads become predicates that make a fixed number of linear scans. Wiko's `GOA(?!nna)` is
  rewritten as plain regex.
- The tables are generated (`scripts/dump-rules.php | scripts/translate-rules.py`) and carry a provenance
  header. Compilation is fallible; a unit test compiles every rule.

## Alternatives rejected

- **A backtracking engine** (`fancy-regex`, `pcre2`) with the patterns unchanged. No bound on the work a
  crafted User-Agent can cause.
- **Unicode mode.** It changes `\b`, `\w` and case folding for non-ASCII bytes, where PHP uses the C locale.

## Evidence

The committed fixtures compare the port with PHP on 952 cases: rule by rule on the 703 that list every
rule that matches, answer by answer on the rest. They keep a positive witness for every rule. Seven of
them record intended differences. A one-off comparison during development, on a larger list and on
generated strings, found no difference either; it left nothing committed, so the fixtures are the
evidence.
