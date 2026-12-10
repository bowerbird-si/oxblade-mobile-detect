# Laravel for Rust

This page shows how the package plugs into a Laravel for Rust application that renders Blade with oxblade: one provider to add, and the directives work in every view.

## Register the provider

Add the crate with its `laravel` feature, and oxblade's Blade provider before this package's:

```toml
[dependencies]
oxblade-laravel = "0.5"
oxblade-mobile-detect = { git = "https://github.com/bowerbird-si/oxblade-mobile-detect", features = ["laravel"] }
```

```rust
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use oxblade_mobile_detect::laravel::MobileDetectServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        providers.add(MobileDetectServiceProvider::new());
    })
    // ...
```

Laravel for Rust has no package discovery: the provider goes into `with_providers` by hand. It may come after `oxblade_laravel::BladeServiceProvider` or before it; the directives are registered when the Blade provider boots.

## What the provider does

- Its configuration hook registers the 24 directives and the three helpers with Blade. When a tag name is already taken as a block's closing tag, boot fails with oxblade's message, before any request is served.
- Its registration hook appends the middleware `AddMobileDetectToRequest` to the global middleware.

The middleware reads the request's headers once and keeps one detector for the rest of the request. The directives and the helpers read it back. Nothing is stored in Laravel's `Context`, in the session or in a log, and the User-Agent is never printed by `Debug`.

## Outside a request

A view rendered where the middleware did not run sees the empty detector, which is not mobile: a queued job, a console command, a task spawned outside the request's task, and a render that starts after the response has begun. PHP answers the same where there is no HTTP request.

## In handlers

```rust
use laravel::http::Request;
use oxblade_mobile_detect::MobileDetect;
use oxblade_mobile_detect::laravel;

async fn index(request: Request) -> String {
    let detect = laravel::mobile_detect();
    let from_request = MobileDetect::from_request(&request);
    format!("{} {}", detect.is_tablet(), from_request.is_mobile())
}
```

`laravel::mobile_detect()` returns a copy of the request's detector, or of the empty one outside a request. It is the equivalent of PHP's `app('mobile-detect')` and of the `MobileDetect` facade; nothing is bound in the container under that name.

## Without the middleware

An application that does not want the middleware can remove it, as for any package's middleware. Every directive then takes its "not mobile" branch:

```rust
Application::configure()
    .with_middleware(|middleware, _| {
        middleware.remove::<oxblade_mobile_detect::laravel::AddMobileDetectToRequest>();
    })
```

## Caching

The directives choose a branch from more than the User-Agent: `Accept`, the fallback User-Agent headers, the WAP headers, `Ua-Cpu` and CloudFront's viewer headers all change the verdict. A page that uses them must not be cached by URL alone for everyone, and `Vary: User-Agent` is not enough. Key the cache by every verdict the page uses, or do not share the page.

`CloudFront-Is-Mobile-Viewer` and `CloudFront-Is-Tablet-Viewer` are trusted as any header is. They count only when the prepared User-Agent is `Amazon CloudFront`: when the request has no User-Agent and a `CloudFront-*` header reached the origin, or when a client sends that User-Agent itself.

## The checker

`cargo run -- blade:check` knows the directives and the helpers' argument types, as it knows the application's own. `mobile_detect::is()` needs a key; `mobile_detect::is_mobile()` takes none.
