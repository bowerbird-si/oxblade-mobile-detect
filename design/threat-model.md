# Threat model

Written 6 December 2026, before the first release. `security_sensitive = true` because the package
parses request headers.

## What crosses the trust boundary

Only the request's headers. Any client can send any bytes in:

- `User-Agent` and the seven fallback headers Mobile Detect reads (`X-Operamini-Phone-Ua`,
  `X-Device-User-Agent`, `X-Original-User-Agent`, `X-Skyfire-Phone`, `X-Bolt-Phone-Ua`, `Device-Stock-Ua`,
  `X-Ucbrowser-Device-Ua`);
- the fourteen headers `checkHttpHeadersForMobile()` reads: `Accept`, `Ua-Cpu` and twelve whose presence
  alone means "mobile";
- any `CloudFront-*` header.

Templates, registrations and configuration are application code and are trusted.

## What the package does with them

1. The middleware (`AddMobileDetectToRequest`) copies the recognised headers once into a `MobileDetect`.
   It keeps the prepared User-Agent, at most 500 bytes, and four booleans. Other headers are skipped
   after their names are compared against a fixed list.
2. One detector lives in a task-local for the rest of the request's task. Nothing is written to Laravel's
   `Context` (queued jobs copy it), to logs, to sessions or to error messages. `Debug` prints the length
   of the User-Agent, never its bytes.
3. `isMobile()` and `isTablet()` are computed once per detector and remembered (`OnceLock`).
4. Rules run with the Rust `regex` crate on bytes. It has no backreferences and no look-around, and its
   time is linear in the input. The six PCRE lookaheads were translated into five predicates that make a
   fixed number of linear scans over the input.
5. The verdict selects a branch of a template. The package itself never writes header text to the
   response.

## Bounds

| Input | Bound | Where |
| --- | --- | --- |
| User-Agent | 500 bytes, as PHP | `prepare()` |
| Rules per verdict | 193 regexes, short-circuit on the first match; worst case about 96 000 byte steps | `engine.rs` |
| `Accept`, `Ua-Cpu` | scanned whole: one substring search each, bounded by the HTTP server's header size limit | `from_headers` |
| Header names | compared in a 32-byte stack buffer; longer names are ignored | `header()` |
| Duplicate headers | the last value wins; no list grows with the input | `from_headers` |
| Memory | one detector of at most about 520 bytes per request; no cache keyed by input | `laravel.rs` |

## Attacks and what stops them

| Threat | Result |
| --- | --- |
| A User-Agent crafted to make a regex backtrack for ever | Not possible: the engine never backtracks; every predicate is a fixed number of linear scans. |
| Invalid bytes, NUL, control characters, a cut that splits a UTF-8 character | Handled as bytes; no panic, no repair. The fuzz target and the `headers` fixtures cover them. |
| Thousands of headers, or one repeated | Each costs one name comparison; duplicates replace their predecessor. |
| A client that claims to be a phone, or sends `CloudFront-Is-Mobile-Viewer: true` straight to the origin | Accepted: detection is presentation logic. It is never an authorization decision, and the docs say so. |
| A shared cache that stores one device's page for everyone | Not caused by the package. The docs tell applications to key their cache by the verdicts a page uses, or not to share the page; `Vary: User-Agent` is not enough because other headers change the verdict. |
| A rule table that fails to compile | Every verdict is `false` (not mobile), so a page still renders; `every_rule_compiles` fails first in CI. |
| A registration that collides with another package's block directive | Boot fails with oxblade's error (`try_register_blade_extensions`); nothing fails at request time. |
| Work spawned outside the request's task, queued jobs, commands | See the empty detector: not mobile, as PHP outside a request. |

## Out of scope

The HTTP server's header limits and the framework's request parsing. What the application does with the
verdict.

## Checks

- `tests/conformance.rs`: the header cases, including invalid bytes and the 500-byte cut.
- `tests/laravel.rs`: concurrent requests with opposite devices, renders outside a request, a failed
  registration.
- `fuzz/fuzz_targets/detect.rs`: arbitrary bytes as a header set.
