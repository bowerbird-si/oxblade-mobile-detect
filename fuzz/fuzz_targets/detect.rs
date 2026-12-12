//! A header set as arbitrary bytes, through the detector.
//!
//! Inputs beginning with NUL have a length-prefixed User-Agent and header name/value pairs.
//! Other inputs use the text corpus format of one name=value pair per line.

#![no_main]

use libfuzzer_sys::fuzz_target;
use std::{collections::BTreeMap, sync::LazyLock};

use oxblade_mobile_detect::{BladeDirective, MobileDetect, UA_HEADERS};
use serde_json::Value;

#[path = "../../crates/oxblade-mobile-detect/tests/common/mod.rs"]
mod common;

type Headers = Vec<(String, Vec<u8>)>;

static PHP_CASES: LazyLock<(Value, Value)> = LazyLock::new(|| {
    (
        serde_json::from_str(include_str!("../../conformance/cases/headers.json")).unwrap(),
        serde_json::from_str(include_str!("../../conformance/fixtures/headers.json")).unwrap(),
    )
});

const KEYS: [&str; 24] = [
    "iphone",
    "ipad",
    "androidos",
    "ios",
    "samsungtablet",
    "kindle",
    "asustablet",
    "generictablet",
    "xiaomi",
    "wiko",
    "safari",
    "chrome",
    "firefox",
    "bot",
    "mobilebot",
    "tv",
    "console",
    "watch",
    "desktopmode",
    "webkit",
    "android",
    "nosuchrule",
    "",
    "iPadOS",
];

fn header_set(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| match line.iter().position(|byte| *byte == b'=') {
            Some(at) => {
                let name = String::from_utf8_lossy(&line[..at]).into_owned();
                (name, line[at + 1..].to_vec())
            }
            None => ("User-Agent".to_owned(), line.to_vec()),
        })
        .collect()
}

fn field<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (length, rest) = input.split_at_checked(2)?;
    let length = usize::from(u16::from_le_bytes(length.try_into().unwrap()));
    let (field, rest) = rest.split_at_checked(length)?;
    *input = rest;
    Some(field)
}

fn binary(mut input: &[u8]) -> (&[u8], Headers) {
    let ua = field(&mut input).unwrap_or_default();
    let mut headers = Vec::new();
    while let Some(name) = field(&mut input) {
        let Some(value) = field(&mut input) else { break };
        headers.push((String::from_utf8_lossy(name).into_owned(), value.to_vec()));
    }
    (ua, headers)
}

fn given(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes != b"0"
}

fn trim_and_cut(bytes: &[u8]) -> &[u8] {
    let keep = |byte: &u8| !matches!(byte, 0 | b' ' | b'\t' | b'\r' | b'\n' | 0x0b);
    let Some(start) = bytes.iter().position(keep) else {
        return &[];
    };
    let end = bytes.iter().rposition(keep).unwrap() + 1;
    &bytes[start..end.min(start + 500)]
}

fn reference_join(headers: &Headers) -> Option<Vec<u8>> {
    let by_name: BTreeMap<_, _> = headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase().replace('_', "-"), value.as_slice()))
        .collect();
    let values: Vec<&[u8]> = UA_HEADERS
        .iter()
        .filter_map(|name| by_name.get(&name.to_ascii_lowercase()).copied())
        .filter(|value| given(value))
        .collect();
    if values.is_empty() {
        return by_name
            .keys()
            .any(|name| name.starts_with("cloudfront-"))
            .then(|| b"Amazon CloudFront".to_vec());
    }
    Some(trim_and_cut(&values.join(&b' ')).to_vec())
}

fn hex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn php_fixture(index: usize) {
    let (cases, fixtures) = &*PHP_CASES;
    let cases = cases["cases"].as_array().unwrap();
    let case = &cases[index % cases.len()];
    let out = &fixtures["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == case["id"])
        .unwrap()["out"];
    let headers = common::headers(case);
    let items = || {
        headers
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_slice()))
    };
    let detect = match case["ua"].as_str() {
        Some(ua) => MobileDetect::from_headers_and_user_agent(items(), ua),
        None => MobileDetect::from_headers(items()),
    };
    assert_eq!(
        detect.user_agent(),
        out["user_agent_hex"].as_str().map(hex).as_deref()
    );
    assert_eq!(Some(detect.is_mobile()), out["mobile"].as_bool());
    assert_eq!(Some(detect.is_tablet()), out["tablet"].as_bool());
    assert_eq!(
        Some(detect.check_http_headers_for_mobile()),
        out["check_http_headers_for_mobile"].as_bool()
    );
}

fuzz_target!(|data: &[u8]| {
    if data.len() > 8192 {
        return;
    }
    php_fixture(usize::from(data.last().copied().unwrap_or_default()));

    let (explicit, set) = match data.strip_prefix(&[0]) {
        Some(binary_data) => binary(binary_data),
        None => (data, header_set(data)),
    };
    let items = || set.iter().map(|(name, value)| (name.as_str(), value.as_slice()));
    let detect = MobileDetect::from_headers(items());
    let joined = reference_join(&set);
    assert_eq!(detect.user_agent(), joined.as_deref());

    let standalone = MobileDetect::from_user_agent(explicit);
    let expected_explicit = given(explicit).then(|| trim_and_cut(explicit));
    assert_eq!(standalone.user_agent(), expected_explicit);
    let combined = MobileDetect::from_headers_and_user_agent(items(), explicit);
    assert_eq!(combined.user_agent(), expected_explicit.or(joined.as_deref()));
    assert_eq!(
        combined.check_http_headers_for_mobile(),
        detect.check_http_headers_for_mobile()
    );
    let user_agent = detect.user_agent();

    let (mobile, tablet) = (detect.is_mobile(), detect.is_tablet());
    let rules: Vec<String> = detect.matching_rules().map(str::to_owned).collect();

    // `is(key)` and `matching_rules()` read the same tables.
    for key in KEYS {
        let expected = rules.iter().any(|rule| rule.eq_ignore_ascii_case(key));
        assert_eq!(detect.is(key), expected, "{key:?}: {user_agent:?}");
    }

    // The directive tests are what the PHP handlers compute.
    assert_eq!(detect.check(BladeDirective::Desktop), !mobile, "{user_agent:?}");
    assert_eq!(detect.check(BladeDirective::Handheld), mobile, "{user_agent:?}");
    assert_eq!(detect.check(BladeDirective::Tablet), tablet, "{user_agent:?}");
    assert_eq!(detect.check(BladeDirective::NotTablet), !tablet, "{user_agent:?}");
    assert_eq!(
        detect.check(BladeDirective::Mobile),
        mobile && !tablet,
        "{user_agent:?}"
    );
    assert_eq!(
        detect.check(BladeDirective::NotMobile),
        !mobile || tablet,
        "{user_agent:?}"
    );
    assert!(!detect.check(BladeDirective::Android), "{user_agent:?}");
    assert_eq!(
        detect.check(BladeDirective::Ios),
        detect.is("iOS"),
        "{user_agent:?}"
    );

    // Without a User-Agent only the headers can say "mobile", and no rule matches.
    if user_agent.is_none() {
        assert!(rules.is_empty(), "{user_agent:?}");
        assert_eq!(mobile, detect.check_http_headers_for_mobile(), "{user_agent:?}");
        assert!(!tablet, "{user_agent:?}");
    }

    // A copy answers the same.
    let copy = detect.clone();
    assert_eq!(
        (copy.is_mobile(), copy.is_tablet()),
        (mobile, tablet),
        "{user_agent:?}"
    );
    assert_eq!(copy.user_agent(), user_agent, "{user_agent:?}");
});
