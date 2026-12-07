//! The directives of the PHP package, registered with oxblade.
//!
//! Translated from the `*BladeDirective` classes of riverskies/laravel-mobile-detect 1.3 (commit
//! `0ddb27d31a4a1148875424426b9feda6598f2f14`, MIT licence; its notice is in `NOTICE`).

use std::sync::Arc;

use oxblade::{
    check::Signature,
    engine::EnvironmentBuilder,
    error::{Error, ErrorKind, Result},
    eval::Helper,
    loader::Loader,
    shape::TypeDesc,
    value::Value,
};

use crate::{BladeDirective, MobileDetect};

/// Supplies the detector of the request being rendered.
type Detector = Arc<dyn Fn() -> Arc<MobileDetect> + Send + Sync>;

/// Registers the eight directive families and the `mobile_detect::` helpers
/// (`MobileDetectServiceProvider::boot()`).
///
/// Each opening tag expands to its PHP handler's test, each alternating tag is a plain `@else` and
/// each closing tag an `@endif`. The helpers are the `MobileDetect` facade for templates:
/// `mobile_detect::is_mobile()`, `mobile_detect::is_tablet()` and `mobile_detect::is(key)`, each typed
/// for the checker.
///
/// `detector` returns the detector of the request being rendered. Outside Laravel an application
/// supplies its own: `blade::register(builder, move || detector.clone())?`.
///
/// Returns oxblade's error, without changes, when a tag name already closes a block directive.
pub fn register<L: Loader>(
    builder: EnvironmentBuilder<L>,
    detector: impl Fn() -> Arc<MobileDetect> + Send + Sync + 'static,
) -> Result<EnvironmentBuilder<L>> {
    let detector: Detector = Arc::new(detector);
    let boolean = Signature::new(vec![], TypeDesc::Bool);
    let builder = builder
        .helper_with_signature(
            "mobile_detect::is_mobile",
            flag(Arc::clone(&detector), MobileDetect::is_mobile),
            boolean.clone(),
        )
        .helper_with_signature(
            "mobile_detect::is_tablet",
            flag(Arc::clone(&detector), MobileDetect::is_tablet),
            boolean,
        )
        .helper_with_signature(
            "mobile_detect::is",
            keyed(detector),
            Signature::new(vec![TypeDesc::String], TypeDesc::Bool),
        );
    BladeDirective::ALL
        .into_iter()
        .try_fold(builder, |builder, directive| {
            builder
                .directive(directive.opening_tag(), directive.opening_template())?
                .directive(directive.alternating_tag(), "@else")?
                .directive(directive.closing_tag(), "@endif")
        })
}

fn flag(detector: Detector, test: fn(&MobileDetect) -> bool) -> Helper {
    Arc::new(move |_| Ok(Value::Bool(test(&detector()))))
}

fn keyed(detector: Detector) -> Helper {
    Arc::new(move |args| {
        let [key] = args else {
            return Err(fault("mobile_detect::is expects one rule key"));
        };
        let Some(key) = key.as_str() else {
            return Err(fault("mobile_detect::is expects a rule key as text"));
        };
        Ok(Value::Bool(detector().is(key)))
    })
}

fn fault(message: &'static str) -> Error {
    Error::new(ErrorKind::Render, message, None)
}
