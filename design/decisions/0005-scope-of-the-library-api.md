# 0005: what of the library is ported

6 December 2026.

## Context

The PHP package binds Mobile Detect as `app('mobile-detect')` and aliases it as the `MobileDetect`
facade, so every public function of the library is reachable. The package's own directives call four:
`isMobile()`, `isTablet()`, `is($key)` and, through the constructor, `setUserAgent()` and
`checkHttpHeadersForMobile()`.

## Decision

The port covers what the directives and the facade need for detection: construction from headers or a
User-Agent, `isMobile()`, `isTablet()`, `is($key)` for every rule key, `getUserAgent()`,
`checkHttpHeadersForMobile()`, `getScriptVersion()`, `VERSION`, `getUaHttpHeaders()` and
`getMobileHeaders()`. Everything else is a `diverged` row in `parity.toml`, each with its reason:
`version()`, `mobileGrade()`, the rule and header getters and setters, `match()` with an arbitrary
pattern, the magic `isXxx()` methods, the setters and optional arguments that mutate the shared
instance, and the constants of those features.

## Alternatives rejected

- **Porting the whole library.** `version()` and `mobileGrade()` are separate features with their own
  quirks (PHP float parsing, a stateful cache); nobody has asked for them, and each would widen the
  untrusted-input surface.

## Consequences

- `parity.toml` lists the library's public functions one by one, so the coverage percentage (covered rows
  over all rows) counts them. The PHP package's own abilities are all covered except four documented
  differences.
- `MobileDetect::matching_rules()` names the rules that match. It replaces nothing in PHP; it is there
  for debugging and for the tests.
