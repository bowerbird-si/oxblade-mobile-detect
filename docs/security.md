# Security

This page says what the package reads from a request, what it does with it, and what an application must still do itself. Request headers are untrusted: any client can send any bytes.

## What is read

The middleware reads the headers Mobile Detect reads into one detector: `User-Agent` with its seven fallback headers, `Accept`, `Ua-Cpu`, twelve headers whose presence means "mobile", and every `CloudFront-*` header. Templates, registrations and configuration are application code, and they are trusted. [Detection](detection.md#what-is-read) lists the headers.

## What the package enforces

- **A short input.** The User-Agent the rules run on is cut to 500 bytes, as PHP cuts it, and a detector keeps nothing larger.
- **Bounded work.** The rules are Rust regexes on bytes and five small functions. The regex engine's matching time is linear in the length of its input, so it cannot backtrack without bound. Five of the six patterns that needed a look-ahead are functions that scan the User-Agent a fixed number of times, and the sixth is a plain regex. Whatever a header contains, the work for it is bounded by its length.
- **No repair.** Invalid bytes, NUL bytes and control characters are handled as bytes, without a panic and without a repair.
- **Nothing leaves the request.** A detector keeps the User-Agent and three header facts, and the middleware's is dropped when the request's task ends. `laravel::mobile_detect()` returns a copy: a handler that keeps it keeps that request's User-Agent, 500 bytes at most. Nothing is written to a log, to the session, to Laravel's `Context` or to an error message. `Debug` prints the length of the User-Agent, not its content.
- **No output of its own.** The verdict chooses a branch of a template. The package never writes header text into a response.

Two checks keep these true: `tests/conformance.rs` replays the 65 header cases PHP generated, with invalid bytes and the 500-byte cut, and `fuzz/` has a target that feeds arbitrary bytes to the detector as a header set, with its corpus in `fuzz/corpus/`.

## What the application must still do

- **Never authorize on the device.** A client can claim to be a phone, or send `User-Agent: Amazon CloudFront` with `CloudFront-Is-Mobile-Viewer: true` to the origin directly. Detection is presentation logic: choosing a layout with it is fine, deciding what a user may do is not.
- **Do not cache a page by URL alone.** A page whose HTML depends on the device needs the verdicts it uses in its cache key. `Vary: User-Agent` is not enough, because other headers change the verdict. [The cookbook](cookbook.md#a-cache-key-per-device-class) shows a key.
- **Treat the headers as untrusted input everywhere else.** The package adds no response header and logs nothing. If your own code echoes a request header into a response or a log, escape or drop it there.

Report a vulnerability as [SECURITY.md](../SECURITY.md) says. The maintainer's [threat model](../design/threat-model.md) lists each bound with the code that holds it.
