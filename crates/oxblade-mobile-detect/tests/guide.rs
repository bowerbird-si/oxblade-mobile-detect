//! The code the guide shows. Every snippet in `docs/` runs here, on the devices its page names, so the
//! pages cannot drift from the crate. The Laravel for Rust page is covered by `tests/laravel.rs`.

#![cfg(feature = "blade")]
#![allow(clippy::expect_used, clippy::unwrap_used)]

use oxblade::{engine::Environment, error::Error, loader::MemoryLoader};
use oxblade_mobile_detect::{MobileDetect, blade};
use serde_json::{Value, json};
use std::sync::Arc;

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";
const IPAD: &str = "Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.6 Mobile/15E148 Safari/604.1";
const PIXEL: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36";
const DESKTOP: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

fn render(views: MemoryLoader, page: &str, user_agent: &str, data: &Value) -> Result<String, Error> {
    let detector = Arc::new(MobileDetect::from_user_agent(user_agent));
    blade::register(Environment::builder(views), move || Arc::clone(&detector))?
        .build()
        .render_json(page, data)
}

/// `docs/getting-started.md`, "Detect a device" and "Use the directives".
#[test]
fn getting_started() -> Result<(), Box<dyn std::error::Error>> {
    let phone = MobileDetect::from_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
    );

    assert!(phone.is_mobile());
    assert!(!phone.is_tablet());
    assert!(phone.is("iPhone"));

    let views = MemoryLoader::new().view(
        "greeting",
        "@handheld\nphone\n@elsehandheld\nnot a phone\n@endhandheld\n",
    );
    let detector = Arc::new(MobileDetect::from_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
    ));

    let environment = blade::register(Environment::builder(views), move || Arc::clone(&detector))?.build();
    assert_eq!(
        environment.render_json("greeting", &serde_json::json!({}))?,
        "phone\n"
    );
    Ok(())
}

/// `docs/detection.md`, "Build one".
#[test]
fn detection_builds_one() {
    // One User-Agent.
    let detect = MobileDetect::from_user_agent(
        "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36",
    );
    assert!(detect.is("androidos"));

    // A request's headers: names as they arrived, values as bytes.
    let detect = MobileDetect::from_headers([
        (
            "User-Agent",
            &b"Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X)"[..],
        ),
        ("Accept", &b"text/html"[..]),
    ]);
    assert!(detect.is_tablet());

    // PHP's two-argument constructor: the value wins over the headers' User-Agent.
    let detect = MobileDetect::from_headers_and_user_agent(
        [
            ("User-Agent", &b"Mozilla/5.0 (Windows NT 10.0; Win64; x64)"[..]),
            ("X-Wap-Profile", &b""[..]),
        ],
        &b"Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X)"[..],
    );
    assert!(detect.is_tablet());
    assert!(detect.check_http_headers_for_mobile());
}

/// `docs/directives.md`: the Android branch and the helper that replaces `@android`.
#[test]
fn android_never_takes_its_branch() {
    let views = MemoryLoader::new().view(
        "page",
        "@android\nAndroid\n@elseandroid\nOther\n@endandroid\n---\n@if(mobile_detect::is(\"AndroidOS\"))\n    Android\n@endif",
    );
    assert_eq!(
        render(views.clone(), "page", PIXEL, &json!({})).unwrap(),
        "Other\n---\n    Android\n"
    );
    assert_eq!(
        render(views, "page", DESKTOP, &json!({})).unwrap(),
        "Other\n---\n"
    );
}

/// `docs/directives.md`, "Helpers" and "Writing a block": nesting and a loop.
#[test]
fn directives_nest_and_take_helpers() {
    let views = MemoryLoader::new().view(
        "page",
        "@foreach (item in items)\n    @mobile\n        <li>{{ item.title }}</li>\n    @elsemobile\n        <li>{{ item.title }} ({{ item.year }})</li>\n    @endmobile\n@endforeach",
    );
    let data = json!({ "items": [{ "title": "Owl", "year": 2026 }, { "title": "Heron", "year": 2025 }] });
    // Each tag takes the newline after it; the spaces before a tag stay.
    assert_eq!(
        render(views.clone(), "page", IPHONE, &data).unwrap(),
        "<li>Owl</li>\n                <li>Heron</li>\n    "
    );
    assert_eq!(
        render(views, "page", DESKTOP, &data).unwrap(),
        "<li>Owl (2026)</li>\n                <li>Heron (2025)</li>\n    "
    );
}

/// `docs/cookbook.md`: a layout that follows the device.
#[test]
fn cookbook_layout() {
    let layout = "<!doctype html>\n<html lang=\"en\">\n<head>\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n    <title>@yield('title')</title>\n</head>\n<body>\n<main class=\"@handheld narrow @elsehandheld wide @endhandheld\">\n@yield('content')\n</main>\n</body>\n</html>\n";
    let home = "@extends('layout')\n\n@section('title', 'Bird sightings')\n\n@section('content')\n    <h1>Bird sightings</h1>\n    <ul>\n    @mobile\n        <li>Nearest five today</li>\n    @elsemobile\n        <li>This week's list</li>\n    @endmobile\n    </ul>\n@stop\n";
    let views = MemoryLoader::new().view("layout", layout).view("home", home);
    // `@handheld` holds for a tablet too; `@mobile` is for a phone only.
    for (user_agent, column, line) in [
        (IPHONE, "narrow", "Nearest five today"),
        (IPAD, "narrow", "This week's list"),
        (DESKTOP, "wide", "This week's list"),
    ] {
        let html = render(views.clone(), "home", user_agent, &json!({})).unwrap();
        assert!(html.contains(&format!("<main class=\" {column} \">")), "{html}");
        assert!(html.contains("<title>Bird sightings</title>"), "{html}");
        assert!(
            html.contains(&format!("    <ul>\n            <li>{line}</li>\n        </ul>")),
            "{html}"
        );
    }
}

/// `docs/home.toml`: the column and the list in one template.
#[test]
fn home_example() {
    let views = MemoryLoader::new().view(
        "page",
        "<main class=\"@handheld narrow @elsehandheld wide @endhandheld\">\n    <ul>\n    @mobile\n        <li>Nearest five today</li>\n    @elsemobile\n        <li>This week's list</li>\n    @endmobile\n    </ul>\n</main>\n",
    );
    for (user_agent, column, line) in [
        (IPHONE, "narrow", "Nearest five today"),
        (IPAD, "narrow", "This week's list"),
        (DESKTOP, "wide", "This week's list"),
    ] {
        let expected = format!(
            "<main class=\" {column} \">\n    <ul>\n            <li>{line}</li>\n        </ul>\n</main>\n"
        );
        assert_eq!(
            render(views.clone(), "page", user_agent, &json!({})).unwrap(),
            expected
        );
    }
}

/// `docs/cookbook.md`: a store link per operating system.
#[test]
fn cookbook_store_link() {
    let views = MemoryLoader::new().view(
        "page",
        "@if(mobile_detect::is(\"AndroidOS\"))\n    <a href=\"{{ play_link }}\">Get it on Google Play</a>\n@elseif(mobile_detect::is(\"iOS\"))\n    <a href=\"{{ app_store_link }}\">Download on the App Store</a>\n@endif",
    );
    let data = json!({
        "play_link": "https://play.google.com/store/apps/details?id=example.birds",
        "app_store_link": "https://apps.apple.com/app/example-birds/id1234567890",
    });
    assert_eq!(
        render(views.clone(), "page", PIXEL, &data).unwrap(),
        "<a href=\"https://play.google.com/store/apps/details?id=example.birds\">Get it on Google Play</a>\n"
    );
    assert_eq!(
        render(views.clone(), "page", IPHONE, &data).unwrap(),
        "<a href=\"https://apps.apple.com/app/example-birds/id1234567890\">Download on the App Store</a>\n"
    );
    assert_eq!(render(views, "page", DESKTOP, &data).unwrap(), "");
}

/// `docs/cookbook.md`: a cache key per device class.
#[test]
fn cookbook_cache_key() {
    /// The class of device a page was rendered for: one input to the key of a cached page.
    fn device_class(user_agent: &str) -> &'static str {
        let detect = MobileDetect::from_user_agent(user_agent);
        if detect.is_tablet() {
            "tablet"
        } else if detect.is_mobile() {
            "mobile"
        } else {
            "desktop"
        }
    }

    assert_eq!(
        device_class(
            "Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.6 Mobile/15E148 Safari/604.1"
        ),
        "tablet"
    );
    assert_eq!(
        device_class(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1"
        ),
        "mobile"
    );
    assert_eq!(
        device_class(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"
        ),
        "desktop"
    );
}

/// `docs/troubleshooting.md`: a tag glued to a word, an argument oxblade can read, and a PHP
/// expression on a tag. The first two templates are the fixtures `tag-glued-to-word-*` and
/// `closing-tag-glued-to-word-*`: Laravel compiles a scanned tag at the first place its name occurs.
#[test]
fn troubleshooting_cases() {
    let views = MemoryLoader::new().view(
        "page",
        "<p@handheld></p>\n@handheld\nA\n@elsehandheld\nB\n@endhandheld\n",
    );
    assert_eq!(
        render(views.clone(), "page", IPHONE, &json!({})).unwrap(),
        "<p></p>\n@handheld\nA\n"
    );
    assert_eq!(render(views, "page", DESKTOP, &json!({})).unwrap(), "<pB\n");

    let views = MemoryLoader::new().view(
        "page",
        "@handheld\nA\n@elsehandheld\nB\n@endhandheld\nx@endhandheld",
    );
    assert_eq!(
        render(views.clone(), "page", IPHONE, &json!({})).unwrap(),
        "A\nx@endhandheld"
    );
    assert_eq!(
        render(views, "page", DESKTOP, &json!({})).unwrap(),
        "B\nx@endhandheld"
    );

    let views = MemoryLoader::new().view("page", "@desktop(true)\nA\n@elsedesktop\nB\n@enddesktop\n");
    assert_eq!(render(views, "page", DESKTOP, &json!({})).unwrap(), "A\n");

    let views = MemoryLoader::new().view("page", "@tablet($x ? 'y' : 'z')\nA\n@elsetablet\nB\n@endtablet\n");
    let error = render(views, "page", IPHONE, &json!({})).expect_err("does not compile");
    assert!(error.to_string().contains("expected an expression"), "{error}");
    assert!(error.kind == oxblade::error::ErrorKind::Syntax, "{error}");
}
