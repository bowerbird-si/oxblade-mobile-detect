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

1. The middleware (`AddMobileDetectToRequest`) reads the recognised headers into a `MobileDetect`.
   It keeps the prepared User-Agent, at most 500 bytes, and three header facts. While it reads, it
   holds at most 500 bytes from the start of each User-Agent header value and 500 from the value's
   first byte that is not whitespace: 8,000 bytes of scratch for eight populated slots, 9,000 for a
   moment when a later value replaces a full slot, and 9,500 while the join builds its 500-byte result
   beside them (`Kept`, `UserAgentJoin`). `Accept` and `Ua-Cpu` are examined as they arrive and nothing
   of them is kept. Other headers are skipped after their names are compared against a fixed list.
2. One detector lives in a task-local for the rest of the request's task. Nothing is written to Laravel's
   `Context` (queued jobs copy it), to logs, to sessions or to error messages. `Debug` prints the length
   of the User-Agent, never its bytes.
3. `isMobile()` and `isTablet()` are computed once per detector and remembered (`OnceLock`).
4. Rules run with the Rust `regex` crate on bytes. It has no backreferences and no look-around, and its
   matching time is linear in the length of the input: the crate visits no state twice for the same
   starting position, and the bounded backtracker it may use is capped. The six PCRE lookaheads were
   translated into five predicates that make a fixed number of linear scans over the input, and one
   rewritten pattern.
5. The verdict selects a branch of a template. The package itself never writes header text to the
   response.

## Bounds

| Input | Bound | Where |
| --- | --- | --- |
| User-Agent | 500 bytes, as PHP; the vector that holds it has that capacity and no more | `prepared()`, `UserAgentJoin::finish()` |
| Rules per verdict | 193 rules, short-circuit on the first match; each match is linear in the 500 bytes (the `regex` crate's guarantee), and each predicate is a fixed number of linear scans | `engine.rs` |
| `Accept`, `Ua-Cpu` | examined as they arrive, nothing kept: up to four substring searches of `Accept` (one per marker) and one of `Ua-Cpu`, each linear in the header's length times its marker's (at most 29 bytes), so bounded by the HTTP server's header size limit | `from_headers()`, `contains()` |
| User-Agent header values | at most 9,500 bytes of scratch while the headers are read, whatever their length: 8,000 for eight populated slots, 1,000 more for a moment while a value replaces a full slot's, 500 for the result; linear scans to find the first byte that is not whitespace | `Kept::new()`, `UserAgentJoin::finish()` |
| Header names | compared in a 32-byte stack buffer; a longer name counts only when its first 11 bytes are `CloudFront-` | `header()` |
| Duplicate headers | the last value wins; no list grows with the input | `from_headers()` |
| Memory | one detector of at most 500 bytes of User-Agent, three header facts and two cached verdicts per request; no cache keyed by input | `detect.rs`, `laravel.rs` |

## Attacks and what stops them

| Threat | Result |
| --- | --- |
| A User-Agent crafted to make a regex backtrack for ever | Not possible: the engine's matching time is linear in the input, and every predicate is a fixed number of linear scans. |
| Invalid bytes, NUL, control characters, a cut that splits a UTF-8 character | Handled as bytes; no panic, no repair. The fuzz target and the `headers` fixtures cover them. |
| Thousands of headers, or one repeated | Each costs one name comparison, and a repeated `Accept` or `Ua-Cpu` its value searches again; duplicates replace their predecessor. |
| A client that claims to be a phone, or sends `CloudFront-Is-Mobile-Viewer: true` straight to the origin | Accepted: detection is presentation logic. It is never an authorization decision, and the docs say so. |
| A shared cache that stores one device's page for everyone | Not caused by the package. The docs tell applications to key their cache by the verdicts a page uses, or not to share the page; `Vary: User-Agent` is not enough because other headers change the verdict. |
| A rule table that fails to compile | The rules answer `false`, so `is()` never matches and a page still renders. `checkHttpHeadersForMobile()` and the CloudFront viewer flags still count, as they do not use the rules. `every_rule_compiles` fails first in CI. |
| A registration that collides with another package's block directive | Boot fails with oxblade's error (`try_register_blade_extensions`); nothing fails at request time. |
| Work spawned outside the request's task, queued jobs, commands | See the empty detector: not mobile, as PHP outside a request. |
| A handler that keeps the copy `mobile_detect()` returns | It holds that request's User-Agent, 500 bytes at most, for as long as the handler holds it. Application code decides; the middleware's own detector is dropped with the request's task. |

## Out of scope

The HTTP server's header limits and the framework's request parsing. What the application does with the
verdict.

## Checks

- `tests/conformance.rs`: the header cases, including invalid bytes and the 500-byte cut.
- `tests/laravel.rs`: concurrent requests with opposite devices, renders outside a request, a failed
  registration.
- `fuzz/fuzz_targets/detect.rs`: arbitrary bytes as a header set.
