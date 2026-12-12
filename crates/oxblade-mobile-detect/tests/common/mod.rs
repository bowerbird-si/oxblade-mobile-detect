//! Shared access to the PHP fixtures and cases. Every assertion names its case, so a failure points
//! at it.

#![allow(dead_code)]

use serde_json::Value;
use std::path::PathBuf;

/// The repository root: `conformance/` lives there, outside the crate.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: std::path::PathBuf) -> Value {
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The cases of a group: `(id, case)`.
pub fn cases(group: &str) -> Vec<(String, Value)> {
    let file = read(root().join(format!("conformance/cases/{group}.json")));
    file["cases"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|case| (text(&case["id"]), case.clone()))
        .collect()
}

/// A top-level member of a group's cases file.
pub fn cases_file(group: &str) -> Value {
    read(root().join(format!("conformance/cases/{group}.json")))
}

/// The outputs of a group: `(id, out)`.
pub fn outputs(group: &str) -> Vec<(String, Value)> {
    let file = read(root().join(format!("conformance/fixtures/{group}.json")));
    file["cases"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|case| (text(&case["id"]), case["out"].clone()))
        .collect()
}

/// A fixture file as a whole, provenance included.
pub fn fixture(group: &str) -> Value {
    read(root().join(format!("conformance/fixtures/{group}.json")))
}

/// Every case of a group with PHP's output for it, as `(id, case, out)`. The two are checked to line
/// up: a test fails here when an output has no case, or comes in another order. For generated groups, the fixture also carries
/// the inputs.
pub fn paired(group: &str) -> Vec<(String, Value, Value)> {
    let cases = if matches!(group, "soups" | "negative-rules" | "vendor-agents") {
        fixture(group)["cases"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|case| (text(&case["id"]), case.clone()))
            .collect()
    } else {
        cases(group)
    };
    let outputs = outputs(group);
    assert_eq!(outputs.len(), cases.len(), "{group}: as many outputs as cases");
    let mut paired = Vec::with_capacity(cases.len());
    for ((out_id, out), (case_id, case)) in outputs.into_iter().zip(cases) {
        assert_eq!(out_id, case_id, "{group}: the fixture and the case disagree");
        paired.push((case_id, case, out));
    }
    paired
}

pub fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

/// The one template a case renders: its own for Rust, else the one PHP rendered.
pub fn template(case: &Value) -> String {
    case.get("rust").map(text).unwrap_or_else(|| text(&case["php"]))
}

/// The views a directive case renders, as `(name, template)`. A case with `views` names them as an
/// application names its files; any other case is one page with the template it renders.
pub fn views(case: &Value) -> Vec<(String, String)> {
    if let Some(named) = case["views"].as_object() {
        return named
            .iter()
            .map(|(name, template)| (name.clone(), text(template)))
            .collect();
    }
    vec![("page".to_owned(), template(case))]
}

/// The page a directive case renders.
pub fn page(case: &Value) -> String {
    case["page"].as_str().unwrap_or("page").to_owned()
}

/// A header value as a case writes it: text; `{"hex": "..."}` for bytes that are not text; or a list
/// of parts, where `[text, count]` is `text` repeated `count` times.
pub fn header_value(value: &Value) -> Vec<u8> {
    if let Some(text) = value.as_str() {
        return text.as_bytes().to_vec();
    }
    if let Some(hex) = value["hex"].as_str() {
        return (0..hex.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("valid hex"))
            .collect();
    }
    let parts = value.as_array().expect("text, hex or a list of parts");
    if let [Value::String(text), Value::Number(count)] = parts.as_slice() {
        return text
            .repeat(count.as_u64().expect("a count") as usize)
            .into_bytes();
    }
    parts.iter().flat_map(header_value).collect()
}

/// The headers of a case as `(name, value)` pairs, for [`oxblade_mobile_detect::MobileDetect::from_headers`].
pub fn headers(case: &Value) -> Vec<(String, Vec<u8>)> {
    case["headers"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, value)| (name.clone(), header_value(value)))
        .collect()
}

/// PHP's `$_SERVER` key for a header, with `HTTP_` dropped and underscores turned into hyphens.
pub fn http_name(server_key: &str) -> String {
    server_key.trim_start_matches("HTTP_").replace('_', "-")
}
