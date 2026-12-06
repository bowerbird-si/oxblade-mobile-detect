//! Rust port of riverskies/laravel-mobile-detect: device detection Blade directives such as
//! @desktop, @mobile, @tablet and @handheld for oxblade and Laravel for Rust.
//!
//! Upstream: <https://github.com/riverskies/laravel-mobile-detect>. The detection is a translation
//! of Mobile Detect (<https://github.com/serbanghita/Mobile-Detect>), the library it uses.
//!
//! ```
//! use oxblade_mobile_detect::{BladeDirective, MobileDetect};
//!
//! let iphone = MobileDetect::from_user_agent(
//!     "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
//! );
//! assert!(iphone.is_mobile());
//! assert!(!iphone.is_tablet());
//! assert!(iphone.check(BladeDirective::Mobile));
//! assert!(iphone.is("iOS"));
#![forbid(unsafe_code)]

mod detect;

pub use detect::{MOBILE_HEADERS, SCRIPT_VERSION, UA_HEADERS, BladeDirective, MobileDetect, MobileHeader};

#[cfg(feature = "blade")]
pub mod blade;

#[cfg(feature = "laravel")]
pub mod laravel;

/// The version of this crate.
///
/// ```
/// assert_eq!(oxblade_mobile_detect::version(), env!("CARGO_PKG_VERSION"));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
