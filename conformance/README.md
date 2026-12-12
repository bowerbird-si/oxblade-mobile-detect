# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
riverskies/laravel-mobile-detect and Mobile Detect, and writes the results to `fixtures/`. The Rust
tests compare the package's output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins riverskies/laravel-mobile-detect 1.3
├── fixtures/    PHP's output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.

## Groups

| Group | What a case is | What PHP records |
| --- | --- | --- |
| `user-agents` | one User-Agent | `isMobile()`, `isTablet()`, every rule that matches |
| `synthetic` | one User-Agent built to witness one rule (`rule` names it) | same |
| `soups` | nothing in `cases/`; the generator builds 464 strings from a fixed token list and a fixed seed | same, and the string itself |
| `vendor-agents` | a deterministic sample from the pinned library's UA list | PHP verdicts, rule matches and each sampled string |
| `negative-rules` | a mutation of a positive witness for each rule | PHP's `is($rule)` result and the mutated string |
| `headers` | a set of request headers | `isMobile()`, `isTablet()`, `checkHttpHeadersForMobile()`, `getUserAgent()` as hex |
| `is` | a User-Agent and a list of keys | `is($key)` for each key |
| `library` | one case | `getScriptVersion()`, `VERSION`, `getUaHttpHeaders()`, `getMobileHeaders()` and the tag names of the eight directive classes |
| `directives` | a template and a device | the HTML Laravel renders with the real provider |
| `differences` | PHP behaviour the port does not reproduce | what PHP answers or renders |

## Counting

`[fixtures] count` in `parity.toml` is the number of `id` entries across the eight files in `fixtures/`.

## Rules the generator enforces

- Every one of Mobile Detect's 193 rules matches at least one User-Agent in `user-agents`, `synthetic` or
  `soups`. Otherwise it exits with the names of the rules without a witness.
- A `synthetic` case's `rule` must match its User-Agent.
- The locale is `C` and the timezone is UTC.

## Header values

In `headers.json` a value is text, `{"hex": "..."}` for bytes that are not text, or a list of parts where
`[text, count]` is `text` repeated `count` times: `["Mozilla/5.0 ", ["a", 444], "Mobile OPR/12\nzzzzzzzzzz"]`
makes a User-Agent whose 500th byte is a newline. Names are HTTP field names; PHP sees them as
`HTTP_` keys with hyphens turned into underscores.

## Templates

A `directives` case has a `device` (a key of `devices`, `none` for no User-Agent), the template PHP
renders (`php`) and, when the two languages spell the expressions differently, the template the port
renders (`rust`). The Rust tests use `rust` when it is there and `php` otherwise. `data` is the view's
data. A case with `views` instead of `php` names its templates as an application names its view files
(`layout` is `layout.blade.php`); `page` is the one that is rendered, and the others are its layouts.

`vendor-agents` samples up to three User-Agents per vendor from Mobile Detect's MIT-licensed
`tests/UA_List.inc.php`. `negative-rules` mutates a positive witness for each rule until PHP
reports a non-match.
