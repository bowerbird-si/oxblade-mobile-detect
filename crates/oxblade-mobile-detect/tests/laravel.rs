//! The package in a Laravel for Rust application: the provider, its middleware, the helpers and the
//! directives, through real requests.

#![cfg(feature = "laravel")]
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::path::Path;
use std::sync::Arc;

use ::laravel::Application;
use ::laravel::config::{Config, Env};
use ::laravel::foundation::{Providers, ServiceProvider};
use ::laravel::http::Json;
use ::laravel::http::Request;
use ::laravel::testing::{MakesConsoleRequests, MakesHttpRequests};
use ::laravel::view::view;
use common::{cases, cases_file, outputs, page, text};
use oxblade_laravel::{BladeEngine, BladeServiceProvider, try_register_blade_extensions};
use oxblade_mobile_detect::MobileDetect;
use oxblade_mobile_detect::laravel::{self, AddMobileDetectToRequest, MobileDetectServiceProvider};
use serde_json::{Value, json};

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";
const DESKTOP: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn device(id: &str) -> String {
    text(&cases_file("directives")["devices"][id])
}

/// Every directive case with PHP's HTML for it: `(id, case, html)`.
fn directive_cases() -> Vec<(String, Value, String)> {
    let html = outputs("directives");
    cases("directives")
        .into_iter()
        .enumerate()
        .map(|(at, (id, case))| (id, case, text(&html[at].1["html"])))
        .collect()
}

/// Whether a case names several view files. Their names are shared with the other cases of that
/// kind, so each gets an application of its own.
fn named(case: &Value) -> bool {
    case["views"].is_object()
}

fn engine() -> BladeEngine {
    BladeEngine::new()
}

fn with_blade(providers: &mut Providers) {
    providers.add(BladeServiceProvider::new(|_| engine()));
    providers.add(MobileDetectServiceProvider::new());
}

/// Writes every case that is one template as a view `d<N>` served at `/d/N`, `N` its index here.
fn directives_app(root: &Path) -> Application {
    let views = root.join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    let single: Vec<Value> = directive_cases()
        .into_iter()
        .filter(|(_, case, _)| !named(case))
        .map(|(_, case, _)| case)
        .collect();
    let data: Arc<Vec<Value>> = Arc::new(
        single
            .iter()
            .map(|case| case.get("data").cloned().unwrap_or(json!({})))
            .collect(),
    );
    let count = data.len();
    for (index, case) in single.iter().enumerate() {
        std::fs::write(views.join(format!("d{index}.blade.html")), common::template(case))
            .expect("view file");
    }
    Application::configure()
        .for_testing(root)
        .with_providers(with_blade)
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

/// An application whose view files are the ones a case that names several views describes.
fn named_app(root: &Path, case: &Value) -> Application {
    let views = root.join("resources/views");
    std::fs::create_dir_all(&views).expect("views directory");
    for (name, template) in common::views(case) {
        std::fs::write(views.join(format!("{name}.blade.html")), template).expect("view file");
    }
    let page = page(case);
    let data = case.get("data").cloned().unwrap_or(json!({}));
    Application::configure()
        .for_testing(root)
        .with_providers(with_blade)
        .with_routing(move |routing, _| {
            routing.routes(move |routes| {
                routes.get("/page", move || {
                    let page = page.clone();
                    let data = data.clone();
                    async move { view(page, data) }
                });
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
    let all = directive_cases();
    let root = tempfile::tempdir().expect("tempdir");
    let app = directives_app(root.path());
    for (index, (id, case, html)) in all.iter().filter(|(_, case, _)| !named(case)).enumerate() {
        let user_agent = device(&text(&case["device"]));
        let sent = (!user_agent.is_empty()).then_some(user_agent.as_str());
        assert_eq!(get(&app, &format!("/d/{index}"), sent).await, *html, "{id}");
    }
    for (id, case, html) in all.iter().filter(|(_, case, _)| named(case)) {
        let root = tempfile::tempdir().expect("tempdir");
        let app = named_app(root.path(), case);
        let user_agent = device(&text(&case["device"]));
        let sent = (!user_agent.is_empty()).then_some(user_agent.as_str());
        assert_eq!(get(&app, "/page", sent).await, *html, "{id}");
    }
}

#[tokio::test]
async fn concurrent_requests_keep_their_own_device() {
    let root = tempfile::tempdir().expect("tempdir");
    let app = directives_app(root.path());
    let index = |id: &str| {
        directive_cases()
            .iter()
            .filter(|(_, case, _)| !named(case))
            .position(|(case_id, ..)| case_id == id)
            .expect("case")
    };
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
        .with_providers(with_blade)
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
    let app = probe_app(
        root.path(),
        "@desktop D @elsedesktop H @enddesktop|@if(mobile_detect::is_tablet()) t @else n @endif",
        true,
    );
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
    let wap: Value = app
        .get("/detect")
        .header("user-agent", DESKTOP)
        .header("x-wap-profile", "")
        .await
        .json();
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
    assert_eq!(
        blocked["headers"], false,
        "a present Accept decides first, as in PHP"
    );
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
    std::fs::write(
        views.join("page.blade.html"),
        "@tablet T @elsetablet N @endtablet",
    )
    .expect("view file");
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
                routes.get("/mobile", || async {
                    laravel::mobile_detect().is_mobile().to_string()
                });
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
        .with_providers(with_blade)
        .create();
    app.command("blade:check")
        .await
        .assert_successful()
        .assert_output_contains("page");
    std::fs::write(views.join("page.blade.html"), "{{ mobile_detect::is() }}").expect("view file");
    app.command("blade:check").await.assert_failed();
}
