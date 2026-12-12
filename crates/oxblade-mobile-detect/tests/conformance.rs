//! The port against the fixtures PHP generated in the pinned image.

#![allow(clippy::expect_used)]

mod common;

use common::{cases, fixture, header_value, headers, http_name, paired, text};
use oxblade_mobile_detect::{BladeDirective, MOBILE_HEADERS, MobileDetect, SCRIPT_VERSION, UA_HEADERS};
use serde_json::Value;

/// Every fixture records the pinned image: PHP 8.4, the C locale, Mobile Detect 2.8.47.
#[test]
fn fixtures_come_from_the_pinned_image() {
    for group in GROUPS {
        let by = &fixture(group)["generated_by"];
        assert_eq!(by["generator"], "conformance/php/generate.php", "{group}");
        assert_eq!(by["locale"], "C", "{group}");
        assert!(text(&by["php"]).starts_with("8.4."), "{group}: {}", by["php"]);
        assert_eq!(
            by["packages"]["mobiledetect/mobiledetectlib"], "2.8.47",
            "{group}"
        );
        assert_eq!(
            by["packages"]["riverskies/laravel-mobile-detect"], "1.3",
            "{group}"
        );
        assert_eq!(by["packages"]["laravel/framework"], "v13.45.0", "{group}");
    }
}

const GROUPS: [&str; 10] = [
    "user-agents",
    "synthetic",
    "soups",
    "headers",
    "is",
    "library",
    "negative-rules",
    "vendor-agents",
    "directives",
    "differences",
];

fn assert_verdicts(id: &str, detect: &MobileDetect, out: &Value) {
    assert_eq!(
        detect.is_mobile(),
        out["mobile"].as_bool().expect("mobile"),
        "{id}: is_mobile"
    );
    assert_eq!(
        detect.is_tablet(),
        out["tablet"].as_bool().expect("tablet"),
        "{id}: is_tablet"
    );
    // PHP names the rules as it does; the port's keys are lowercased, as `is()` looks them up.
    let expected: Vec<String> = out["rules"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|rule| rule.as_str().expect("a rule key").to_ascii_lowercase())
        .collect();
    assert_eq!(
        detect.matching_rules().map(str::to_owned).collect::<Vec<_>>(),
        expected,
        "{id}: matching rules"
    );
}

#[test]
fn user_agents_match_php() {
    for (id, case, out) in paired("user-agents") {
        assert_verdicts(&id, &MobileDetect::from_user_agent(text(&case["ua"])), &out);
    }
}

#[test]
fn synthetic_witnesses_match_php() {
    for (id, case, out) in paired("synthetic") {
        let detect = MobileDetect::from_user_agent(text(&case["ua"]));
        assert_verdicts(&id, &detect, &out);
        let rule = text(&case["rule"]);
        assert!(detect.is(&rule), "{id}: witnesses {rule}");
    }
}

#[test]
fn soups_match_php() {
    for (id, case, out) in paired("soups") {
        assert_verdicts(&id, &MobileDetect::from_user_agent(text(&case["ua"])), &out);
    }
}

#[test]
fn every_rule_has_a_positive_witness() {
    // The first User-Agent that shows each rule.
    let mut witnesses: std::collections::BTreeMap<&'static str, String> = Default::default();
    for group in ["user-agents", "synthetic", "soups", "vendor-agents"] {
        for (_, case, _) in paired(group) {
            let detect = MobileDetect::from_user_agent(text(&case["ua"]));
            for rule in detect.matching_rules() {
                witnesses.entry(rule).or_insert_with(|| text(&case["ua"]));
            }
        }
    }
    assert_eq!(
        witnesses.len(),
        193,
        "unwitnessed rules are missing from this count"
    );
    // `is()` answers for each rule what its witness shows.
    for (rule, user_agent) in &witnesses {
        assert!(MobileDetect::from_user_agent(user_agent).is(rule), "{rule}");
    }
}

#[test]
fn vendor_user_agents_match_php() {
    for (id, case, out) in paired("vendor-agents") {
        assert_verdicts(&id, &MobileDetect::from_user_agent(text(&case["ua"])), &out);
    }
}

#[test]
fn every_rule_has_a_php_negative_witness() {
    let cases = paired("negative-rules");
    let mut rules = std::collections::BTreeSet::new();
    for (id, case, out) in cases {
        let rule = text(&case["rule"]);
        let detect = MobileDetect::from_user_agent(text(&case["ua"]));
        assert_eq!(
            out["matches"].as_bool(),
            Some(false),
            "{id}: PHP negative witness"
        );
        assert!(!detect.is(&rule), "{id}: {rule}");
        assert!(rules.insert(rule), "{id}: repeated rule");
    }
    assert_eq!(rules.len(), 193);
}

#[test]
fn headers_match_php() {
    for (id, case, out) in paired("headers") {
        let pairs = headers(&case);
        let all = || {
            pairs
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_slice()))
        };
        // A case may carry an explicit User-Agent: the two-argument constructor, where the value
        // wins over the headers'.
        let detect = match case["ua"].as_str() {
            Some(user_agent) => MobileDetect::from_headers_and_user_agent(all(), user_agent),
            None => MobileDetect::from_headers(all()),
        };
        assert_eq!(
            detect.is_mobile(),
            out["mobile"].as_bool().expect("mobile"),
            "{id}: is_mobile"
        );
        assert_eq!(
            detect.is_tablet(),
            out["tablet"].as_bool().expect("tablet"),
            "{id}: is_tablet"
        );
        assert_eq!(
            detect.check_http_headers_for_mobile(),
            out["check_http_headers_for_mobile"].as_bool().expect("headers"),
            "{id}: check_http_headers_for_mobile"
        );
        let expected = match &out["user_agent_hex"] {
            Value::Null => None,
            hex => Some(header_value(&serde_json::json!({ "hex": hex }))),
        };
        assert_eq!(detect.user_agent(), expected.as_deref(), "{id}: user_agent");
    }
}

#[test]
fn a_header_name_is_matched_without_regard_to_case_or_separator() {
    let iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";
    let desktop = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
    for name in ["USER-AGENT", "user_agent", "uSeR-aGeNt"] {
        let detect = MobileDetect::from_headers([(name, iphone)]);
        assert_eq!(detect.user_agent(), Some(iphone.as_bytes()), "{name}");
        assert!(detect.is_mobile(), "{name}");
    }
    for name in ["x_wap_profile", "X-WAP-PROFILE"] {
        assert!(
            MobileDetect::from_headers([(name, desktop)]).is_mobile(),
            "{name}"
        );
    }
    // A name that occurs twice keeps its last value.
    let detect = MobileDetect::from_headers([("User-Agent", iphone), ("user-agent", desktop)]);
    assert_eq!(detect.user_agent(), Some(desktop.as_bytes()));
}

#[test]
fn is_keys_match_php() {
    for (id, case, out) in paired("is") {
        let detect = MobileDetect::from_user_agent(text(&case["ua"]));
        let answers = out["is"].as_object().expect("answers");
        for key in case["keys"].as_array().into_iter().flatten() {
            let key = key.as_str().expect("a rule key");
            let answer = answers
                .get(key)
                .expect("PHP answered the key")
                .as_bool()
                .expect("a boolean");
            assert_eq!(detect.is(key), answer, "{id}: is({key})");
        }
    }
}

#[test]
fn library_facts_match_php() {
    let [(_, _, out)] = paired("library").try_into().expect("one library case");
    assert_eq!(SCRIPT_VERSION, text(&out["script_version"]));
    assert_eq!(SCRIPT_VERSION, text(&out["version"]));
    let php: Vec<String> = out["ua_http_headers"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|key| http_name(key.as_str().expect("key")))
        .collect();
    assert_eq!(php.len(), UA_HEADERS.len());
    for (php, ours) in php.iter().zip(UA_HEADERS) {
        assert!(php.eq_ignore_ascii_case(ours), "{php} vs {ours}");
    }
    // The order comes from the list of keys the generator wrote: a JSON object's order is not a contract.
    let order: Vec<String> = out["mobile_headers_order"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|key| http_name(key.as_str().expect("key")))
        .collect();
    for (php, ours) in order.iter().zip(MOBILE_HEADERS) {
        assert!(php.eq_ignore_ascii_case(ours.name), "{php} vs {}", ours.name);
    }
    let mobile = out["mobile_headers"].as_object().expect("mobile headers");
    assert_eq!(order.len(), MOBILE_HEADERS.len());
    assert_eq!(mobile.len(), MOBILE_HEADERS.len());
    for ours in MOBILE_HEADERS {
        let (_, expected) = mobile
            .iter()
            .find(|(key, _)| http_name(key).eq_ignore_ascii_case(ours.name))
            .expect("PHP lists the header");
        let contains: Option<Vec<&str>> = expected["matches"]
            .as_array()
            .map(|marks| marks.iter().map(|mark| mark.as_str().expect("mark")).collect());
        assert_eq!(
            contains,
            ours.contains.map(|marks| marks.to_vec()),
            "{}",
            ours.name
        );
    }
}

/// The PHP classes' `openingTag()`, `alternatingTag()` and `closingTag()`, next to this port's.
#[test]
fn the_tag_names_match_the_php_classes() {
    let [(_, _, out)] = paired("library").try_into().expect("one library case");
    let tags = out["directive_tags"]
        .as_array()
        .expect("the eight directive classes");
    assert_eq!(tags.len(), BladeDirective::ALL.len());
    for (php, directive) in tags.iter().zip(BladeDirective::ALL) {
        let php: Vec<&str> = php
            .as_array()
            .into_iter()
            .flatten()
            .map(|tag| tag.as_str().expect("tag"))
            .collect();
        assert_eq!(
            php,
            [
                directive.opening_tag(),
                directive.alternating_tag(),
                directive.closing_tag()
            ],
        );
    }
}

#[test]
fn directive_tests_follow_php() {
    for group in ["user-agents", "synthetic"] {
        for (id, case) in cases(group) {
            let detect = MobileDetect::from_user_agent(text(&case["ua"]));
            let (mobile, tablet) = (detect.is_mobile(), detect.is_tablet());
            assert_eq!(detect.check(BladeDirective::Desktop), !mobile, "{id}");
            assert_eq!(detect.check(BladeDirective::Handheld), mobile, "{id}");
            assert_eq!(detect.check(BladeDirective::Tablet), tablet, "{id}");
            assert_eq!(detect.check(BladeDirective::NotTablet), !tablet, "{id}");
            assert_eq!(detect.check(BladeDirective::Mobile), mobile && !tablet, "{id}");
            assert_eq!(detect.check(BladeDirective::NotMobile), !mobile || tablet, "{id}");
            // `@android` never matches, as in PHP: the package asks for `Android`, and the key is `AndroidOS`.
            assert!(!detect.check(BladeDirective::Android), "{id}");
            assert_eq!(detect.check(BladeDirective::Ios), detect.is("iOS"), "{id}");
        }
    }
}

#[test]
fn magic_is_is_order_independent_in_the_port() {
    // PHP: `is('Console')` then `isConsole()` is true/true; the other order is false/false. The port has
    // no shared cache, so `is("console")` is always true for a console.
    let vita = "Mozilla/5.0 (PlayStation Vita 3.61) AppleWebKit/537.36 (KHTML, like Gecko) Silk/3.2";
    assert!(MobileDetect::from_user_agent(vita).is("console"));
    assert!(MobileDetect::from_user_agent(vita).is("Console"));
    // `isAndroid()` is false in PHP too: the key is `AndroidOS`.
    let android = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36";
    assert!(!MobileDetect::from_user_agent(android).is("Android"));
    assert!(MobileDetect::from_user_agent(android).is("AndroidOS"));
}
