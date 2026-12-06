# 0004: `@android` keeps PHP's behaviour

6 December 2026.

## Context

`AndroidBladeDirective::openingHandler()` returns `<?php if(app('mobile-detect')->is('Android')) : ?>`.
Mobile Detect's rule key is `AndroidOS`, and `is()` answers `false` for an unknown key. So `@android`
never takes its first branch, on any device. Confirmed with the real provider: `B ` for a Pixel 7.

## Decision

The port keeps the behaviour. `@android` expands to `mobile_detect::is("Android")`, which is always
`false`. The docs and the `BladeDirective::Android` documentation say why and point to
`is("AndroidOS")`. The bug was reported to the orchestrator for an upstream issue.

## Alternatives rejected

- **Fixing it.** A port promises PHP's output. Templates may have been written around the bug, so a fix
  would change pages after a migration. A later fix is a breaking change in `0.x` and needs a new
  upstream version to follow.

## Consequences

- The fixtures show the else branch for every device (`android-lines-*`).
- `parity.toml` marks the three `android` tags `covered`, not `diverged`.
- `magic-is-…` and the `is()` fixtures record that `is('Android')` is `false` and `is('AndroidOS')` is
  `true` on Android.
