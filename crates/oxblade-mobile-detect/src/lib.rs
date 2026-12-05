//! Rust port of riverskies/laravel-mobile-detect: device detection Blade directives such as
//! @desktop, @mobile, @tablet and @handheld for oxblade and Laravel for Rust.
//!
//! Upstream: <https://github.com/riverskies/laravel-mobile-detect>
//!
//! ```
//! assert_eq!(oxblade_mobile_detect::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!oxblade_mobile_detect::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
