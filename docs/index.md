# oxblade-mobile-detect

Device detection Blade directives (`@desktop`, `@mobile`, `@tablet`, `@handheld`) for oxblade, ported from riverskies/laravel-mobile-detect.

The detection is Mobile Detect 2.8.47, translated from PHP to Rust. PHP itself generated its 952 fixtures in a pinned image, and CI replays them against the port: it answers as Laravel on 945, and the other seven record intended differences. Community package, not affiliated with Laravel.

## Start

| If you want to… | Read |
| --- | --- |
| Add the crate to an application and render a first template | [Getting started](getting-started.md) |
| Register `MobileDetectServiceProvider` and request middleware | [Laravel for Rust](laravel.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Learn the eight directive families and `mobile_detect::*` helpers | [Directives](directives.md) |
| Detect devices in Rust code and inspect which headers count | [Detection](detection.md) |
| Review header size bounds and untrusted-input guarantees | [Security](security.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Build a device layout, OS store link or device-class cache key | [Cookbook](cookbook.md) |

## Reference

| If you want to… | Read |
| --- | --- |
| Diagnose glued tags, empty detectors, proxy headers and `@android` | [Troubleshooting](troubleshooting.md) |

## Migrating

| If you want to… | Read |
| --- | --- |
| Map `riverskies/laravel-mobile-detect` directives and methods to Rust | [Migrating from PHP](migrating-from-php.md) |

The crate has two layers behind Cargo features. `blade` (the default) registers the directives and the helpers on an oxblade environment. `laravel` adds a service provider and a middleware for Laravel for Rust, and turns on `blade`. The detector itself needs no framework.
