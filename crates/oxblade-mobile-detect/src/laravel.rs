//! Laravel for Rust: the service provider, its middleware and the request's detector.
//!
//! Translated from `MobileDetectServiceProvider` and the `MobileDetect` facade of
//! riverskies/laravel-mobile-detect 1.3 (commit `0ddb27d31a4a1148875424426b9feda6598f2f14`, MIT
//! licence; its notice is in `NOTICE`). Laravel for Rust has no package discovery: add the provider
//! to the application's providers, after `oxblade_laravel::BladeServiceProvider`.

use std::sync::{Arc, LazyLock};

use ::laravel::{
    config::{Config, Env},
    container::Registrar,
    foundation::ServiceProvider,
    http::{Middleware, Next, Request, Response},
};
use oxblade_laravel::try_register_blade_extensions;
use tokio::task_local;

use crate::{MobileDetect, blade};

// The detector of the request being handled, set by `AddMobileDetectToRequest`.
task_local! {
    static DETECTOR: Arc<MobileDetect>;
}

static EMPTY: LazyLock<Arc<MobileDetect>> = LazyLock::new(|| Arc::new(MobileDetect::default()));

/// The detector of the request being handled: `app('mobile-detect')`, and the `MobileDetect` facade.
///
/// Outside a request handled by [`AddMobileDetectToRequest`] (a queued job, a command, work spawned
/// outside the request's task, a render after the response has started) this is the empty detector,
/// which is not mobile, as PHP is outside a request.
pub fn mobile_detect() -> MobileDetect {
    current().map_or_else(MobileDetect::default, |detector| (*detector).clone())
}

/// Registers the package's directives and middleware, as `MobileDetectServiceProvider` does.
///
/// Its configuration hook registers the directives and the `mobile_detect::` helpers with Blade; its
/// registration hook adds [`AddMobileDetectToRequest`] to the global middleware. Register it after
/// `oxblade_laravel::BladeServiceProvider`, which registers the directives when it boots. An
/// application can remove the middleware with `middleware.remove::<AddMobileDetectToRequest>()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct MobileDetectServiceProvider;

impl MobileDetectServiceProvider {
    /// Creates the provider.
    pub fn new() -> Self {
        Self
    }
}

impl ServiceProvider for MobileDetectServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        try_register_blade_extensions(config, |builder, _| blade::register(builder, current_or_empty));
    }

    fn register(&self, app: &mut Registrar) {
        app.middleware().append(AddMobileDetectToRequest);
    }
}

/// Reads the request's headers into one detector and keeps it for the whole request: the package's
/// middleware. The directives and [`mobile_detect`] read it back.
#[derive(Clone, Copy, Debug, Default)]
pub struct AddMobileDetectToRequest;

impl Middleware for AddMobileDetectToRequest {
    fn handle(
        &self,
        request: Request,
        next: Next,
    ) -> impl Future<Output = laravel::Result<Response>> + Send {
        DETECTOR.scope(Arc::new(MobileDetect::from_request(&request)), async move {
            Ok(next.run(request).await)
        })
    }
}

impl MobileDetect {
    /// Builds the detector of a request from its headers: what `new MobileDetect` reads in PHP.
    ///
    /// Every header is passed, so any `CloudFront-*` header counts; a header with several values
    /// keeps its last value.
    pub fn from_request(request: &Request) -> Self {
        Self::from_headers(
            request
                .headers()
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_bytes())),
        )
    }
}

/// The detector of the request being handled, when there is one.
fn current() -> Option<Arc<MobileDetect>> {
    DETECTOR.try_with(Arc::clone).ok()
}

fn current_or_empty() -> Arc<MobileDetect> {
    current().unwrap_or_else(|| Arc::clone(&EMPTY))
}
