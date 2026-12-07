# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- The eight directive families of riverskies/laravel-mobile-detect 1.3 for oxblade: `@desktop`,
  `@handheld`, `@tablet`, `@nottablet`, `@mobile`, `@notmobile`, `@android` and `@ios`, each with its
  `@else…` and `@end…` tag. `@android` never matches, as in PHP.
- The helpers `mobile_detect::is_mobile()`, `mobile_detect::is_tablet()` and `mobile_detect::is(key)` for
  templates.
- `MobileDetect`: the detection of Mobile Detect 2.8.47 in Rust, with `isMobile()`, `isTablet()`, `is($key)`
  and the header logic. The 193 rules run as byte regexes without backtracking.
- `MobileDetectServiceProvider` and its middleware for Laravel for Rust, and `mobile_detect()` for handlers.
- 944 fixtures that PHP generated in a pinned image, and a fuzz target with a corpus.
