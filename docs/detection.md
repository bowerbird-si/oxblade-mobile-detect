# Detection

This page explains what the detector reads from a request, what it answers, and where its rules come from. `MobileDetect` is Mobile Detect 2.8.47 for one request, translated from PHP.

## Build one

```rust
use oxblade_mobile_detect::MobileDetect;

// One User-Agent.
let detect = MobileDetect::from_user_agent("Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36");

// A request's headers: names as they arrived, values as bytes.
let detect = MobileDetect::from_headers([
    ("User-Agent", &b"Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X)"[..]),
    ("Accept", &b"text/html"[..]),
]);
```

A detector is immutable and small: it keeps the prepared User-Agent, at most 500 bytes, and three header facts, whatever the size of the headers. `is_mobile()` and `is_tablet()` are computed the first time they are asked for and then remembered, so a detector that serves a whole request runs its rules once.

When PHP's two-argument constructor is what you have, `MobileDetect::from_headers_and_user_agent(headers, user_agent)` lets the value win over the headers' User-Agent, unless it is empty or `"0"`. The headers still count for `check_http_headers_for_mobile()`:

```rust
let detect = MobileDetect::from_headers_and_user_agent(
    [
        ("User-Agent", &b"Mozilla/5.0 (Windows NT 10.0; Win64; x64)"[..]),
        ("X-Wap-Profile", &b""[..]),
    ],
    &b"Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X)"[..],
);

assert!(detect.is_tablet());
assert!(detect.check_http_headers_for_mobile());
```

PHP's constructor reads `$_SERVER` when it gets no headers. The port takes the headers itself: these constructors with what the request carried, or `MobileDetect::from_request(&request)` with a Laravel for Rust request.

## What is read

PHP's `new MobileDetect` reads the request's headers the same way:

- **The User-Agent** is `User-Agent`, then the seven fallback headers `X-Operamini-Phone-Ua`, `X-Device-User-Agent`, `X-Original-User-Agent`, `X-Skyfire-Phone`, `X-Bolt-Phone-Ua`, `Device-Stock-Ua` and `X-Ucbrowser-Device-Ua`, in that order. Each value that is neither empty nor `0` is added with a space after it. The result is trimmed and cut to 500 bytes. A form feed is not trimmed.
- **With no such header**, the User-Agent is `Amazon CloudFront` when any `CloudFront-*` header is present, and absent otherwise.
- **`isMobile()`** answers `true` at once when the User-Agent is `Amazon CloudFront` and `CloudFront-Is-Mobile-Viewer` is exactly `true`. Then it asks the headers, then the rules. `isTablet()` does the same with `CloudFront-Is-Tablet-Viewer`.
- **The headers** are read in `checkHttpHeadersForMobile()`, in this order:
  1. A present `Accept` that contains none of `application/x-obml2d`, `application/vnd.rim.html`, `text/vnd.wap.wml` and `application/vnd.wap.xhtml+xml` ends the check with `false`, before any other header is looked at. The four strings have to match letter for letter.
  2. A present `X-Wap-Profile`, `X-Wap-Clientid`, `Wap-Connection`, `Profile`, `X-Operamini-Phone-Ua`, `X-Nokia-Gateway-Id`, `X-Orange-Id`, `X-Vodafone-3gpdpcontext`, `X-Huawei-Userid`, `Ua-Os`, `X-Mobile-Gateway` or `X-Att-Deviceid` answers `true`, even with an empty value.
  3. A present `Ua-Cpu` answers `true` only when it contains `ARM`.
- **No User-Agent and no mobile header**: not mobile and not a tablet.

Header names match without regard to letter case, and `-` and `_` are the same. A name that occurs twice keeps its last value. The constants `UA_HEADERS` and `MOBILE_HEADERS` list the headers.

Everything is worked on as bytes. A value that is not UTF-8 is detected as PHP detects it: nothing is repaired.

## The answers

| Method | PHP | Answers |
| --- | --- | --- |
| `is_mobile()` | `isMobile()` | mobile, tablets included |
| `is_tablet()` | `isTablet()` | a tablet |
| `is(key)` | `is($key)` | the rule with that key matches |
| `matching_rules()` | — | the keys of every rule that matches |
| `user_agent()` | `getUserAgent()` | the prepared User-Agent, as bytes |
| `check_http_headers_for_mobile()` | `checkHttpHeadersForMobile()` | the headers alone say "mobile" |

`check(BladeDirective)` gives the test behind a directive family. Without a User-Agent, `is()` is `false` for every key.

## Rule keys

Mobile Detect holds 193 rules in five groups: 29 phones, 119 tablets, 16 operating systems, 22 browsers and 7 utilities. `is(key)` searches all five. The keys are the lowercased names in the tables of `src/detect/rules.rs`: `iPhone`, `iPad`, `SamsungTablet`, `Kindle`, `NexusTablet`, `AndroidOS`, `iOS`, `Chrome`, `Safari`, `Bot`, `MobileBot`, `TV`, `Console`, `Watch` and `DesktopMode` are some of them.

`isAndroid` is not a key: the operating system rule is `AndroidOS`. An unknown key is `false`.

## Where the rules come from

The tables in `src/detect/rules.rs` are generated from Mobile Detect 2.8.47 (commit `28e9045`) by `scripts/dump-rules.php` and `scripts/translate-rules.py`. Each pattern is the PHP pattern prefixed with `(?is-u)`: case-insensitive, `.` also matches a newline, and classes such as `\w` and `\b` mean ASCII, which is how PHP runs them. Six patterns with a look-ahead are five short functions in `src/detect/engine.rs` and one rewritten pattern. The regex engine's matching time is linear in the length of its input, so the work for a User-Agent is bounded by its 500 bytes.

After a re-pin of Mobile Detect, run both scripts and commit the result. A unit test compiles every rule.

## How good is the detection

It is whatever Mobile Detect 2.8.47 says. The committed fixtures keep a positive witness for each of the 193 rules, and the port answers as PHP on every case outside the seven that record intended differences. A device the rules do not know is treated as a desktop, and an iPad with "Request Desktop Website" turned on sends a desktop User-Agent and is detected as one.

Detection is presentation logic. A client can send any User-Agent, so never use it to decide what a user may do.
