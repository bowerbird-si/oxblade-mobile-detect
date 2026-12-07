//! The directives and the helpers against the HTML Laravel rendered, on a plain oxblade environment.

#![cfg(feature = "blade")]
#![allow(clippy::expect_used)]

mod common;

use std::sync::Arc;

use common::{cases, cases_file, outputs, page, text, views};
use oxblade::{engine::Environment, error::Error, loader::MemoryLoader};
use oxblade_mobile_detect::{MobileDetect, blade};
use serde_json::{Value, json};

fn device(id: &str) -> String {
    text(&cases_file("directives")["devices"][id])
}

fn render(views: Vec<(String, String)>, page: &str, user_agent: &str, data: &Value) -> Result<String, Error> {
    let detector = Arc::new(MobileDetect::from_user_agent(user_agent));
    let mut loader = MemoryLoader::new();
    for (name, template) in &views {
        loader = loader.view(name.as_str(), template.as_str());
    }
    blade::register(Environment::builder(loader), move || Arc::clone(&detector))?
        .build()
        .render_json(page, data)
}

#[test]
fn directives_render_laravels_html() {
    let outputs = outputs("directives");
    let cases = cases("directives");
    assert_eq!(outputs.len(), 159);
    for ((id, out), (_, case)) in outputs.iter().zip(&cases) {
        let html = render(
            views(case),
            &page(case),
            &device(&text(&case["device"])),
            case.get("data").unwrap_or(&json!({})),
        );
        assert_eq!(
            html.unwrap_or_else(|error| panic!("{id}: {error}")),
            text(&out["html"]),
            "{id}"
        );
    }
}

#[test]
fn a_tag_that_closes_a_block_is_rejected() {
    let detector = Arc::new(MobileDetect::default());
    let builder = Environment::builder(MemoryLoader::new())
        .block_directive_fn("notice", "enddesktop", |_, body, out, _| out.raw(body.as_str()))
        .expect("the block directive registers");
    let error = blade::register(builder, move || Arc::clone(&detector))
        .err()
        .map(|error| error.to_string());
    assert!(
        error.as_deref().unwrap_or_default().contains("enddesktop"),
        "{error:?}"
    );
}

#[test]
fn an_argument_php_ignores_is_a_compile_error_here() {
    // PHP ignores any argument on a tag. oxblade reads the argument's source, and these two are PHP, not
    // Rust: the template does not compile, where PHP renders it (see the fixtures).
    for (id, case) in cases("differences") {
        if case.get("template").is_some() {
            let error = render(views(&case), &page(&case), &text(&case["ua"]), &json!({})).expect_err(&id);
            assert!(error.kind == oxblade::error::ErrorKind::Syntax, "{id}: {error}");
        }
    }
}
