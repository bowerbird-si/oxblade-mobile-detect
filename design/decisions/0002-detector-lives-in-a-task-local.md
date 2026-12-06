# 0002: the request's detector lives in a task-local

6 December 2026.

## Context

A package's Blade registrations are built once at boot. Their callbacks get no request facts, and
`laravel`'s `Context` has no request headers. PHP reads `$_SERVER` from wherever it is.

## Decision

The package's own middleware, `AddMobileDetectToRequest`, builds one `MobileDetect` from the request and
scopes a package-owned typed task-local around `next.run(request)`. The helpers read it with a fallible
lookup and get the empty detector when there is none.

## Alternatives rejected

- **Laravel's hidden `Context` values.** They are serialised as JSON and copied into queued job payloads,
  so a job could inherit the device of the request that dispatched it. PHP's job sees no request.
- **Shared view data** (`view::share`). Package helpers cannot see the view's data layers, and view data
  can be shadowed by a template variable of the same name.
- **An oxblade extension point for request facts.** Filed as an issue; the task-local needs nothing new.

## Consequences

- A synchronous job or render inside the handler sees the request's detector, as `dispatchSync` does in
  PHP. A task spawned outside, a queued job and a render after the response has started see none.
- Removing the middleware (`middleware.remove::<AddMobileDetectToRequest>()`) turns every verdict into
  "not mobile".
- `laravel::mobile_detect()` returns a copy. A detector is immutable and its verdicts are computed once,
  so the copy costs at most 500 bytes and no repeated rule work.
