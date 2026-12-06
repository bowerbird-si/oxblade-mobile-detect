//! The package in a Laravel for Rust application: the provider, its middleware, the helpers and the
//! directives, through real requests.

#![cfg(feature = "laravel")]
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::path::Path;
use std::sync::Arc;

use common::{cases, cases_file, outputs, text};
use ::laravel::Application;
use ::laravel::config::{Config, Env};
use ::laravel::foundation::{Providers, ServiceProvider};
use ::laravel::http::Request;
use ::laravel::http::Json;
use ::laravel::testing::{MakesConsoleRequests, MakesHttpRequests};
use ::laravel::view::view;
use oxblade_laravel::{BladeEngine, BladeServiceProvider, try_register_blade_extensions};
use oxblade_mobile_detect::MobileDetect;
use oxblade_mobile_detect::laravel::{self, AddMobileDetectToRequest, MobileDetectServiceProvider};
use serde_json::{Value, json};

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";
const DESKTOP: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn device(id: &str) -> String {
    text(&cases_file("directives")["devices"][id])
}

/// The template a case renders: its own for Rust, else the one PHP rendered.
fn template(case: &Value) -> String {
    case.get("rust").map(text).unwrap_or_else(|| text(&case["php"]))
}

fn engine() -> BladeEngine {
    BladeEngine::new()
}

fn with_blade(providers: &mut Providers) {
    providers.add(BladeServiceProvider::new(|_| engine()));
    providers.add(MobileDetectServiceProvider::new());
}

/// Writes every directive case as a view `d<N>` served at `/d/N`.
fn directives_app(root: &Path) -> Application {
    let views = root.join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    let data: Arc<Vec<Value>> = Arc::new(
        cases("directives").iter().map(|(_, case)| case.get("data").cloned().unwrap_or(json!({}))).collect(),
    );
    let count = data.len();
    for (index, (_, case)) in cases("directives").iter().enumerate() {
        std::fs::write(views.join(format!("d{index}.blade.html")), template(case)).expect("view file");
    }
    Application::configure()
        .for_testing(root)
        .with_providers(|providers| with_blade(providers))
        .with_routing(move |routing, _| {
            routing.routes(move |routes| {
                for index in 0..count {
                    let data = Arc::clone(&data);
                    routes.get(&format!("/d/{index}"), move || {
                        let data = Arc::clone(&data);
                        async move { view(format!("d{index}.blade.html"), data[index].clone()) }
                    });
                }
            });
        })
        .create()
}

async fn get(app: &Application, uri: &str, user_agent: Option<&str>) -> String {
    let request = app.get(uri);
    let request = match user_agent {
        Some(user_agent) => request.header("user-agent", user_agent),
        None => request,
    };
    request.await.text()
}

#[tokio::test]
async fn requests_render_laravels_html() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = directives_app(root.path());
    for (index, ((id, out), (_, case))) in outputs("directives").iter().zip(&cases("directives")).enumerate() {
        let user_agent = &device(&text(&case["device"]));
        let html = get(&app, &format!("/d/{index}"), (!user_agent.is_empty()).then_some(user_agent)).await;
        assert_eq!(html, text(&out["html"]), "{id}");
    }
}

#[tokio::test]
async fn concurrent_requests_keep_their_own_device() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = directives_app(root.path());
    let index = |id: &str| cases("directives").iter().position(|(case_id, _)| case_id == id).expect("case");
    let (iphone, desktop) = (index("desktop-lines-iphone"), index("desktop-lines-desktop"));
    let (iphone_page, desktop_page) = (format!("/d/{iphone}"), format!("/d/{desktop}"));
    let (iphone_ua, desktop_ua) = (device("iphone"), device("desktop"));
    for _ in 0..32 {
        let (a, b, c, d) = tokio::join!(
            get(&app, &iphone_page, Some(&iphone_ua)),
            get(&app, &desktop_page, Some(&desktop_ua)),
            get(&app, &iphone_page, Some(&desktop_ua)),
            get(&app, &desktop_page, Some(&iphone_ua)),
        );
        assert_eq!(a, "B\n");
        assert_eq!(b, "A\n");
        assert_eq!(c, "A\n");
        assert_eq!(d, "B\n");
    }
}

/// An application with one view `page` and the routes `/page` and `/detect`.
fn probe_app(root: &Path, page: &str, middleware: bool) -> Application {
    let views = root.join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    std::fs::write(views.join("page.blade.html"), page).expect("view file");
    Application::configure()
        .for_testing(root)
        .with_providers(|providers| with_blade(providers))
        .with_middleware(move |global, _| {
            if !middleware {
                global.remove::<AddMobileDetectToRequest>();
            }
        })
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/page", || async { view("page", json!({})) });
                routes.get("/detect", |request: Request| async move {
                    let from_request = MobileDetect::from_request(&request);
                    let shared = laravel::mobile_detect();
                    Json(json!({
                        "shared_mobile": shared.is_mobile(),
                        "shared_tablet": shared.is_tablet(),
                        "request_mobile": from_request.is_mobile(),
                        "request_tablet": from_request.is_tablet(),
                        "headers": shared.check_http_headers_for_mobile(),
                        "user_agent": shared.user_agent().map(String::from_utf8_lossy),
                    }))
                });
            });
        })
        .create()
}

#[tokio::test]
async fn handlers_and_helpers_read_the_request_detector() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = probe_app(root.path(), "@desktop D @elsedesktop H @enddesktop|@if(mobile_detect::is_tablet()) t @else n @endif", true);
    // As in Blade, the space between a tag and its content belongs to the tag.
    for (user_agent, expected) in [(IPHONE, "H | n "), (DESKTOP, "D | n ")] {
        assert_eq!(get(&app, "/page", Some(user_agent)).await, expected);
        let facts: Value = app.get("/detect").header("user-agent", user_agent).await.json();
        assert_eq!(facts["shared_mobile"], user_agent == IPHONE);
        assert_eq!(facts["request_mobile"], user_agent == IPHONE);
        assert_eq!(facts["shared_tablet"], false);
        assert_eq!(facts["request_tablet"], false);
    }
    // No User-Agent at all: not mobile, as PHP outside a browser.
    assert_eq!(get(&app, "/page", None).await, "D | n ");
    let facts: Value = app.get("/detect").await.json();
    assert_eq!(facts["user_agent"], Value::Null);
    assert_eq!(facts["shared_mobile"], false);
}

#[tokio::test]
async fn cloudfront_and_wap_headers_count() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = probe_app(root.path(), "@handheld H @elsehandheld N @endhandheld", true);
    let tablet: Value = app
        .get("/detect")
        .header("cloudfront-is-tablet-viewer", "true")
        .await
        .json();
    assert_eq!(tablet["request_tablet"], true);
    assert_eq!(tablet["request_mobile"], false);
    assert_eq!(tablet["user_agent"], "Amazon CloudFront");
    let wap: Value = app.get("/detect").header("user-agent", DESKTOP).header("x-wap-profile", "").await.json();
    assert_eq!(wap["headers"], true);
    assert_eq!(wap["request_mobile"], true);
    assert_eq!(get(&app, "/page", Some(DESKTOP)).await, "N ");
    let blocked: Value = app
        .get("/detect")
        .header("user-agent", DESKTOP)
        .header("accept", "text/html")
        .header("x-wap-profile", "x")
        .await
        .json();
    assert_eq!(blocked["headers"], false, "a present Accept decides first, as in PHP");
    assert_eq!(blocked["request_mobile"], false);
}

#[tokio::test]
async fn render_outside_a_request_is_not_mobile() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = probe_app(root.path(), "@handheld H @elsehandheld N @endhandheld", true);
    let html = app
        .scope(async || view("page", json!({})).render().map(|html| html.into_string()))
        .await
        .expect("the view renders");
    assert_eq!(html, "N ");
    let outside = app.scope(async || laravel::mobile_detect().is_mobile()).await;
    assert!(!outside);
}

#[tokio::test]
async fn the_middleware_can_be_removed() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = probe_app(root.path(), "@handheld H @elsehandheld N @endhandheld", false);
    assert_eq!(get(&app, "/page", Some(IPHONE)).await, "N ");
}

#[tokio::test]
async fn the_provider_may_come_before_the_blade_provider() {
    let root = tempfile::tempdir().expect("tempdir");
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    std::fs::write(views.join("page.blade.html"), "@tablet T @elsetablet N @endtablet").expect("view file");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(MobileDetectServiceProvider::new());
            providers.add(BladeServiceProvider::new(|_| engine()));
        })
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/page", || async { view("page", json!({})) });
            });
        })
        .create();
    assert_eq!(get(&app, "/page", Some(&device("ipad"))).await, "T ");
    assert_eq!(get(&app, "/page", Some(IPHONE)).await, "N ");
}

/// A package whose block directive closes with `@enddesktop`, registered before this package.
struct Closing;

impl ServiceProvider for Closing {
    fn config(&self, config: &mut Config, _: &Env) {
        try_register_blade_extensions(config, |builder, _| {
            builder.block_directive_fn("notice", "enddesktop", |_, body, out, _| out.raw(body.as_str()))
        });
    }
}

#[tokio::test]
async fn a_failed_registration_stops_boot() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(Closing);
            providers.add(BladeServiceProvider::new(|_| engine()));
            providers.add(MobileDetectServiceProvider::new());
        })
        .create();
    let error = app.boot().await.map(|_| ()).unwrap_err().to_string();
    assert!(error.contains("enddesktop"), "{error}");
}

#[tokio::test]
async fn without_the_blade_provider_the_middleware_still_shares_the_detector() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(MobileDetectServiceProvider::new());
        })
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/mobile", || async { laravel::mobile_detect().is_mobile().to_string() });
            });
        })
        .create();
    assert_eq!(get(&app, "/mobile", Some(IPHONE)).await, "true");
    assert_eq!(get(&app, "/mobile", Some(DESKTOP)).await, "false");
}

#[tokio::test]
async fn the_checker_knows_the_directives_and_the_helpers() {
    let root = tempfile::tempdir().expect("tempdir");
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    std::fs::write(
        views.join("page.blade.html"),
        "@desktop @if(mobile_detect::is_tablet()) t @endif {{ mobile_detect::is(\"iPhone\") }} @enddesktop",
    )
    .expect("view file");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| with_blade(providers))
        .create();
    app.command("blade:check").await.assert_successful().assert_output_contains("page");
    std::fs::write(views.join("page.blade.html"), "{{ mobile_detect::is() }}").expect("view file");
    app.command("blade:check").await.assert_failed();
}
