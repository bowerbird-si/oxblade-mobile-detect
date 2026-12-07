//! The Laravel for Rust quick start from the README. It needs an application, so CI compiles it with the
//! `laravel` feature and does not run it.

#[cfg(feature = "laravel")]
fn main() {
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};
    use oxblade_mobile_detect::laravel::MobileDetectServiceProvider;

    let _application = laravel::Application::configure()
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(MobileDetectServiceProvider::new());
        })
        .create();
}

#[cfg(not(feature = "laravel"))]
fn main() {}
