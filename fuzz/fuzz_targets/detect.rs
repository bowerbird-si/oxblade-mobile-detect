//! A header set as arbitrary bytes, through the detector.
//!
//! The input is a list of `name=value` lines. A line without `=` is a User-Agent by itself.

#![no_main]

use libfuzzer_sys::fuzz_target;
use oxblade_mobile_detect::{BladeDirective, MobileDetect};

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

fuzz_target!(|data: &[u8]| {
    let set = header_set(data);
    let names: Vec<(&str, &[u8])> = set.iter().map(|(name, value)| (name.as_str(), value.as_slice())).collect();
    let detect = MobileDetect::from_headers(names);
    let user_agent = detect.user_agent().map(<[u8]>::to_vec);

    // The prepared User-Agent is at most 500 bytes, whatever came in.
    assert!(user_agent.as_deref().map_or(true, |user_agent| user_agent.len() <= 500), "{user_agent:?}");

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
    assert_eq!(detect.check(BladeDirective::Mobile), mobile && !tablet, "{user_agent:?}");
    assert_eq!(detect.check(BladeDirective::NotMobile), !mobile || tablet, "{user_agent:?}");
    assert!(!detect.check(BladeDirective::Android), "{user_agent:?}");
    assert_eq!(detect.check(BladeDirective::Ios), detect.is("iOS"), "{user_agent:?}");

    // Without a User-Agent only the headers can say "mobile", and no rule matches.
    if user_agent.is_none() {
        assert!(rules.is_empty(), "{user_agent:?}");
        assert_eq!(mobile, detect.check_http_headers_for_mobile(), "{user_agent:?}");
        assert!(!tablet, "{user_agent:?}");
    }

    // A copy answers the same.
    let copy = detect.clone();
    assert_eq!((copy.is_mobile(), copy.is_tablet()), (mobile, tablet), "{user_agent:?}");
    assert_eq!(copy.user_agent(), user_agent.as_deref(), "{user_agent:?}");
});
