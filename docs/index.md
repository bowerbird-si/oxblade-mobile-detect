# oxblade-mobile-detect

The device directives of riverskies/laravel-mobile-detect for oxblade: `@desktop`, `@mobile`, `@tablet` and `@handheld`, with four more families. Community package, not affiliated with Laravel.

The detection is Mobile Detect 2.8.47, translated from PHP to Rust. PHP itself generated its 952 fixtures in a pinned image, and CI replays them against the port: it answers as Laravel on 945, and the other seven record intended differences.

| If you want to… | Read |
| --- | --- |
| Add the package to an application and render a first template | [Getting started](getting-started.md) |
| Learn the eight directive families and the helpers | [Directives](directives.md) |
| Detect a device in Rust code, or see which headers count | [Detection](detection.md) |
| Use the package in a Laravel for Rust application | [Laravel for Rust](laravel.md) |
| Build a layout, a store link or a cache key with it | [Cookbook](cookbook.md) |
| Find the Rust equivalent of a PHP call | [Migrating from PHP](migrating-from-php.md) |
| Fix a template that renders wrong | [Troubleshooting](troubleshooting.md) |
| Know what the package does with an untrusted header | [Security](security.md) |

The crate has two layers behind Cargo features. `blade` (the default) registers the directives and the helpers on an oxblade environment. `laravel` adds a service provider and a middleware for Laravel for Rust, and turns on `blade`. The detector itself needs no framework.
