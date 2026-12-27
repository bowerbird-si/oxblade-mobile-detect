# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-mobile-detect = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
oxblade-mobile-detect = "0.5"
```

## [0.4.0] - 2026-12-23

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.
- `LICENSES/MIT.txt`. From kit `v0.3.24` on, `oss-check` requires the MIT licence text when `NOTICE` states
  the MIT licence outside the upstream's section, as it does for the second PHP package this port
  translates. The crate's `include` list is unchanged, so the file is not packaged.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-mobile-detect = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-mobile-detect = "0.4"
```

## [0.3.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-mobile-detect = "0.2"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-mobile-detect = "0.3"
```


## [0.2.1] - 2026-12-12

### Fixed

- Key cached pages by both mobile and tablet verdicts so requests with different flags get separate entries.
- Check binary header inputs and all detector constructors in the fuzz target against a reference join and PHP fixtures.
- Cover sampled Mobile Detect vendor agents and negative witnesses for every translated rule in conformance tests.
- Upgrade the package kit to 0.3.20.

## [0.2.0] - 2026-12-11

Requires `oxblade` 0.6 (for the default `blade` feature) and `oxblade-laravel` 0.6 / `laravel-rust` 0.3 (for the `laravel` feature).

### Changed

- **Breaking:** requires `oxblade` 0.6 (was 0.5), `oxblade-laravel` 0.6 (was 0.5) and `laravel-rust` 0.3 (was 0.2). The standalone detector without default features still has no framework dependency.

### Migration from 0.1

Update `oxblade` (and `oxblade-laravel` / `laravel-rust` when using the `laravel` feature) together with `oxblade-mobile-detect`. No changes are needed to provider registration, templates or detector calls.

Before:

```toml
[dependencies]
laravel-rust = "0.2"
oxblade-laravel = "0.5"
oxblade-mobile-detect = { version = "0.1", features = ["laravel"] }
```

After:

```toml
[dependencies]
laravel-rust = "0.3"
oxblade-laravel = "0.6"
oxblade-mobile-detect = { version = "0.2", features = ["laravel"] }
```

If you use plain `oxblade` without the `laravel` feature, update `oxblade` to `"0.6"` and `oxblade-mobile-detect` to `"0.2"`.

## [0.1.0] - 2026-12-10

### Added

- The eight directive families of riverskies/laravel-mobile-detect 1.3 for oxblade: `@desktop`,
  `@handheld`, `@tablet`, `@nottablet`, `@mobile`, `@notmobile`, `@android` and `@ios`, each with its
  `@else…` and `@end…` tag. `@android` never matches, as in PHP.
- The helpers `mobile_detect::is_mobile()`, `mobile_detect::is_tablet()` and `mobile_detect::is(key)` for
  templates.
- `MobileDetect`: the detection of Mobile Detect 2.8.47 in Rust, built with `from_user_agent()`,
  `from_headers()` or `from_headers_and_user_agent()`, and answering `is_mobile()`, `is_tablet()`,
  `is(key)`, `user_agent()`, `matching_rules()`, `check_http_headers_for_mobile()`, the header lists
  `UA_HEADERS` and `MOBILE_HEADERS`, and `SCRIPT_VERSION`. The 193 rules run as byte regexes and
  five small functions, in time linear in the input.
- `MobileDetectServiceProvider` and its middleware for Laravel for Rust, and `mobile_detect()` for
  handlers.
- 952 fixtures that PHP generated in a pinned image, and a fuzz target with a corpus. Seven of the
  fixtures record intended differences from PHP, each listed in the README's "Differences from PHP".
