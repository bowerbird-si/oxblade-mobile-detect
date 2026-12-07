//! Device detection for one request.
//!
//! Translated from Mobile Detect 2.8.47 (`Mobile_Detect.php`, commit
//! `28e9045958dcaf771f9b56564549d5b174e38b0e`, MIT licence; its notice is in `NOTICE`):
//! `setUserAgent()`, `checkHttpHeadersForMobile()`, `isMobile()`, `isTablet()` and `is()`. The eight
//! directive tests are translated from the directive classes of riverskies/laravel-mobile-detect 1.3
//! (commit `0ddb27d31a4a1148875424426b9feda6598f2f14`, MIT licence).

use std::fmt;
use std::sync::OnceLock;

mod engine;
mod rules;

use engine::compiled;

/// The version of Mobile Detect whose rules this crate translates (`Mobile_Detect::VERSION`,
/// `getScriptVersion()`).
pub const SCRIPT_VERSION: &str = "2.8.47";

/// The headers that can carry a user agent (`getUaHttpHeaders()`), in Mobile Detect's order.
pub const UA_HEADERS: [&str; 8] = [
    "User-Agent",
    "X-Operamini-Phone-Ua",
    "X-Device-User-Agent",
    "X-Original-User-Agent",
    "X-Skyfire-Phone",
    "X-Bolt-Phone-Ua",
    "Device-Stock-Ua",
    "X-Ucbrowser-Device-Ua",
];

/// What an `Accept` header must contain to say "mobile".
const ACCEPT_MARKS: [&str; 4] = [
    "application/x-obml2d",
    "application/vnd.rim.html",
    "text/vnd.wap.wml",
    "application/vnd.wap.xhtml+xml",
];

/// A header `checkHttpHeadersForMobile()` looks at (`getMobileHeaders()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MobileHeader {
    /// The HTTP header name.
    pub name: &'static str,
    /// Substrings the value must contain; `None` when presence alone is enough.
    pub contains: Option<&'static [&'static str]>,
}

/// The headers `checkHttpHeadersForMobile()` looks at (`getMobileHeaders()`), in Mobile Detect's order.
pub const MOBILE_HEADERS: [MobileHeader; 14] = [
    MobileHeader {
        name: "Accept",
        contains: Some(&ACCEPT_MARKS),
    },
    MobileHeader {
        name: "X-Wap-Profile",
        contains: None,
    },
    MobileHeader {
        name: "X-Wap-Clientid",
        contains: None,
    },
    MobileHeader {
        name: "Wap-Connection",
        contains: None,
    },
    MobileHeader {
        name: "Profile",
        contains: None,
    },
    MobileHeader {
        name: "X-Operamini-Phone-Ua",
        contains: None,
    },
    MobileHeader {
        name: "X-Nokia-Gateway-Id",
        contains: None,
    },
    MobileHeader {
        name: "X-Orange-Id",
        contains: None,
    },
    MobileHeader {
        name: "X-Vodafone-3gpdpcontext",
        contains: None,
    },
    MobileHeader {
        name: "X-Huawei-Userid",
        contains: None,
    },
    MobileHeader {
        name: "Ua-Os",
        contains: None,
    },
    MobileHeader {
        name: "X-Mobile-Gateway",
        contains: None,
    },
    MobileHeader {
        name: "X-Att-Deviceid",
        contains: None,
    },
    MobileHeader {
        name: "Ua-Cpu",
        contains: Some(&["ARM"]),
    },
];

/// What one request's headers say about its device: PHP's `Detection\MobileDetect` for one request.
///
/// A detector is immutable. Build one from a User-Agent with [`MobileDetect::from_user_agent`] or from
/// the request's headers with [`MobileDetect::from_headers`]. PHP's setters and the optional arguments
/// of its methods replace what the shared instance holds; here, build a new detector instead.
///
/// Every value is worked on as bytes, cut where PHP cuts it, and never repaired or re-encoded.
#[derive(Clone)]
pub struct MobileDetect {
    user_agent: Option<Vec<u8>>,
    header_mobile: bool,
    cloudfront_mobile: bool,
    cloudfront_tablet: bool,
    mobile: OnceLock<bool>,
    tablet: OnceLock<bool>,
}

/// The device test behind one directive family of the PHP package: its `BladeDirectiveInterface`
/// implementations. Each has an opening, an alternating and a closing tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BladeDirective {
    /// `@desktop`: not [`is_mobile`](MobileDetect::is_mobile).
    Desktop,
    /// `@handheld`: [`is_mobile`](MobileDetect::is_mobile).
    Handheld,
    /// `@tablet`: [`is_tablet`](MobileDetect::is_tablet).
    Tablet,
    /// `@nottablet`: not [`is_tablet`](MobileDetect::is_tablet).
    NotTablet,
    /// `@mobile`: mobile and not a tablet.
    Mobile,
    /// `@notmobile`: not mobile, or a tablet.
    NotMobile,
    /// `@android`. It never matches, as in PHP: the package asks for the rule key `Android`, and Mobile
    /// Detect's key is `AndroidOS`. Use [`is`](MobileDetect::is) with `"AndroidOS"` to find Android.
    Android,
    /// `@ios`: the rule `iOS`.
    Ios,
}

impl BladeDirective {
    /// The eight directives, in the order the PHP provider registers them.
    pub const ALL: [BladeDirective; 8] = [
        BladeDirective::Desktop,
        BladeDirective::Handheld,
        BladeDirective::Tablet,
        BladeDirective::NotTablet,
        BladeDirective::Mobile,
        BladeDirective::NotMobile,
        BladeDirective::Android,
        BladeDirective::Ios,
    ];

    /// The opening tag (`openingTag()`), as in `@desktop`.
    pub fn opening_tag(self) -> &'static str {
        match self {
            BladeDirective::Desktop => "desktop",
            BladeDirective::Handheld => "handheld",
            BladeDirective::Tablet => "tablet",
            BladeDirective::NotTablet => "nottablet",
            BladeDirective::Mobile => "mobile",
            BladeDirective::NotMobile => "notmobile",
            BladeDirective::Android => "android",
            BladeDirective::Ios => "ios",
        }
    }

    /// The alternating tag (`alternatingTag()`), as in `@elsedesktop`.
    pub fn alternating_tag(self) -> &'static str {
        match self {
            BladeDirective::Desktop => "elsedesktop",
            BladeDirective::Handheld => "elsehandheld",
            BladeDirective::Tablet => "elsetablet",
            BladeDirective::NotTablet => "elsenottablet",
            BladeDirective::Mobile => "elsemobile",
            BladeDirective::NotMobile => "elsenotmobile",
            BladeDirective::Android => "elseandroid",
            BladeDirective::Ios => "elseios",
        }
    }

    /// The closing tag (`closingTag()`), as in `@enddesktop`.
    pub fn closing_tag(self) -> &'static str {
        match self {
            BladeDirective::Desktop => "enddesktop",
            BladeDirective::Handheld => "endhandheld",
            BladeDirective::Tablet => "endtablet",
            BladeDirective::NotTablet => "endnottablet",
            BladeDirective::Mobile => "endmobile",
            BladeDirective::NotMobile => "endnotmobile",
            BladeDirective::Android => "endandroid",
            BladeDirective::Ios => "endios",
        }
    }

    /// What the opening tag expands to: the PHP class's `openingHandler()`, one for one.
    #[cfg(feature = "blade")]
    pub(crate) fn opening_template(self) -> &'static str {
        match self {
            BladeDirective::Desktop => "@if(!mobile_detect::is_mobile())",
            BladeDirective::Handheld => "@if(mobile_detect::is_mobile())",
            BladeDirective::Tablet => "@if(mobile_detect::is_tablet())",
            BladeDirective::NotTablet => "@if(!mobile_detect::is_tablet())",
            BladeDirective::Mobile => "@if(mobile_detect::is_mobile() && !mobile_detect::is_tablet())",
            BladeDirective::NotMobile => "@if(!mobile_detect::is_mobile() || mobile_detect::is_tablet())",
            BladeDirective::Android => "@if(mobile_detect::is(\"Android\"))",
            BladeDirective::Ios => "@if(mobile_detect::is(\"iOS\"))",
        }
    }
}

/// Characters PHP's `trim()` removes.
const TRIM: [u8; 6] = [b' ', b'\t', b'\n', b'\r', 0, 0x0B];

/// The longest User-Agent PHP keeps (`substr($userAgent, 0, 500)`).
const USER_AGENT_LIMIT: usize = 500;

/// The headers this crate reads.
#[derive(Clone, Copy)]
enum Header {
    /// One of [`UA_HEADERS`], by index.
    UserAgent(usize),
    /// `X-Operamini-Phone-Ua`: a fallback User-Agent, and a sign of a mobile device.
    UserAgentAndMobile,
    /// `Accept`.
    Accept,
    /// `Ua-Cpu`.
    UaCpu,
    /// A header whose presence means "mobile".
    Mobile,
    /// `CloudFront-Is-Mobile-Viewer`.
    CloudFrontMobile,
    /// `CloudFront-Is-Tablet-Viewer`.
    CloudFrontTablet,
    /// Any other `CloudFront-*` header.
    CloudFront,
}

impl MobileDetect {
    /// Builds a detector from a User-Agent value (`setUserAgent()`).
    ///
    /// An empty value or `"0"` means no User-Agent, as in PHP.
    pub fn from_user_agent(user_agent: impl AsRef<[u8]>) -> Self {
        let user_agent = user_agent.as_ref();
        Self {
            user_agent: (!user_agent.is_empty() && user_agent != b"0").then(|| {
                let mut bytes = user_agent.to_vec();
                prepare(&mut bytes);
                bytes
            }),
            ..Self::default()
        }
    }

    /// Builds a detector from HTTP headers (`__construct($headers)`).
    ///
    /// Names are HTTP field names such as `"User-Agent"`, matched without regard to case; a name that
    /// occurs twice keeps its last value, as in a PHP array. Any number of other headers may be
    /// passed: the ones in [`UA_HEADERS`] and [`MOBILE_HEADERS`] and every `CloudFront-*` header are
    /// read, the rest are skipped.
    pub fn from_headers<'a, V: AsRef<[u8]>>(headers: impl IntoIterator<Item = (&'a str, V)>) -> Self {
        // Values wait here in arrival order; each slot says where one User-Agent value starts and ends.
        let mut values: Vec<u8> = Vec::new();
        let mut slots: [Option<(usize, usize)>; UA_HEADERS.len()] = [None; UA_HEADERS.len()];
        let mut accept: Option<(usize, usize)> = None;
        let mut ua_cpu: Option<(usize, usize)> = None;
        let mut mobile_header = false;
        let mut cloudfront = false;
        let mut cloudfront_mobile = false;
        let mut cloudfront_tablet = false;
        for (name, value) in headers {
            let value = value.as_ref();
            let start = values.len();
            match header(name) {
                Some(Header::UserAgent(index)) => {
                    values.extend_from_slice(value);
                    slots[index] = Some((start, values.len()));
                }
                Some(Header::UserAgentAndMobile) => {
                    values.extend_from_slice(value);
                    slots[1] = Some((start, values.len()));
                    mobile_header = true;
                }
                Some(Header::Accept) => {
                    values.extend_from_slice(value);
                    accept = Some((start, values.len()));
                }
                Some(Header::UaCpu) => {
                    values.extend_from_slice(value);
                    ua_cpu = Some((start, values.len()));
                }
                Some(Header::Mobile) => mobile_header = true,
                Some(Header::CloudFrontMobile) => {
                    cloudfront = true;
                    cloudfront_mobile = value == b"true";
                }
                Some(Header::CloudFrontTablet) => {
                    cloudfront = true;
                    cloudfront_tablet = value == b"true";
                }
                Some(Header::CloudFront) => cloudfront = true,
                None => {}
            }
        }
        let value = |range: (usize, usize)| &values[range.0..range.1];
        // checkHttpHeadersForMobile(): a present Accept decides at once, then any mobile header, then Ua-Cpu.
        let header_mobile = match accept {
            Some(range) => ACCEPT_MARKS
                .iter()
                .any(|mark| contains(value(range), mark.as_bytes())),
            None if mobile_header => true,
            None => ua_cpu.is_some_and(|range| contains(value(range), b"ARM")),
        };
        // setUserAgent(): the eight UA headers in order, each value PHP does not see as empty, plus a space.
        let given = |slot: Option<(usize, usize)>| {
            slot.is_some_and(|range| {
                let value = value(range);
                !value.is_empty() && value != b"0"
            })
        };
        let mut user_agent = None;
        if slots.iter().any(|slot| given(*slot)) {
            let alone = slots[0] == Some((0, values.len())) && slots[1..].iter().all(Option::is_none);
            let mut joined = if alone {
                values
            } else {
                let mut joined = Vec::with_capacity(values.len() + UA_HEADERS.len());
                for slot in slots {
                    if given(slot) {
                        joined.extend_from_slice(value(slot.unwrap_or_default()));
                        joined.push(b' ');
                    }
                }
                joined
            };
            // A whitespace-only result stays an empty User-Agent: it does not fall back to CloudFront.
            prepare(&mut joined);
            user_agent = Some(joined);
        } else if cloudfront {
            user_agent = Some(b"Amazon CloudFront".to_vec());
        }
        Self {
            user_agent,
            header_mobile,
            cloudfront_mobile,
            cloudfront_tablet,
            ..Self::default()
        }
    }

    /// The User-Agent the rules run on (`getUserAgent()`): the UA headers as PHP prepared them, or
    /// `Amazon CloudFront`, or `None`.
    pub fn user_agent(&self) -> Option<&[u8]> {
        self.user_agent.as_deref()
    }

    /// Whether the headers alone say "mobile" (`checkHttpHeadersForMobile()`).
    pub fn check_http_headers_for_mobile(&self) -> bool {
        self.header_mobile
    }

    /// Whether the device is mobile, tablets included (`isMobile()`).
    pub fn is_mobile(&self) -> bool {
        *self.mobile.get_or_init(|| {
            self.cloudfront_viewer(self.cloudfront_mobile)
                || self.header_mobile
                || self.rules_match(|rules, user_agent| rules.matches_mobile(user_agent))
        })
    }

    /// Whether the device is a tablet (`isTablet()`).
    pub fn is_tablet(&self) -> bool {
        *self.tablet.get_or_init(|| {
            self.cloudfront_viewer(self.cloudfront_tablet)
                || self.rules_match(|rules, user_agent| rules.matches_tablet(user_agent))
        })
    }

    /// Whether the rule named `key` matches (`is($key)`). Keys are Mobile Detect's, in any case:
    /// `"AndroidOS"`, `"iOS"`, `"iPhone"`, `"Bot"`. An unknown key is `false`.
    pub fn is(&self, key: &str) -> bool {
        self.rules_match(|rules, user_agent| rules.matches_key(key, user_agent))
    }

    /// The key of every rule that matches this detector's User-Agent, in Mobile Detect's order; what
    /// `isMobile()`, `isTablet()` and `is()` decide on. No User-Agent: nothing matches.
    pub fn matching_rules(&self) -> impl Iterator<Item = &'static str> + '_ {
        let user_agent = self.user_agent.as_deref().unwrap_or_default();
        compiled()
            .map(|rules| rules.matching_keys(user_agent))
            .into_iter()
            .flatten()
    }

    /// Whether a directive's test holds: what `@desktop`, `@mobile` and the others branch on.
    pub fn check(&self, directive: BladeDirective) -> bool {
        match directive {
            BladeDirective::Desktop => !self.is_mobile(),
            BladeDirective::Handheld => self.is_mobile(),
            BladeDirective::Tablet => self.is_tablet(),
            BladeDirective::NotTablet => !self.is_tablet(),
            BladeDirective::Mobile => self.is_mobile() && !self.is_tablet(),
            BladeDirective::NotMobile => !self.is_mobile() || self.is_tablet(),
            BladeDirective::Android => self.is("Android"),
            BladeDirective::Ios => self.is("iOS"),
        }
    }

    /// `isMobile()` and `isTablet()` return at once for a CloudFront viewer flag, and only then.
    fn cloudfront_viewer(&self, viewer: bool) -> bool {
        viewer && self.user_agent.as_deref() == Some(b"Amazon CloudFront")
    }

    /// Runs `test` on the rules and the prepared User-Agent. No User-Agent, or a table that failed to
    /// compile: `false`, as PHP's `match()` is without a User-Agent.
    fn rules_match(&self, test: impl FnOnce(&'static engine::Compiled, &[u8]) -> bool) -> bool {
        match (compiled(), self.user_agent.as_deref()) {
            (Some(rules), Some(user_agent)) => test(rules, user_agent),
            _ => false,
        }
    }
}

impl Default for MobileDetect {
    /// A detector without headers: not mobile and not a tablet, as PHP is outside a request.
    fn default() -> Self {
        Self {
            user_agent: None,
            header_mobile: false,
            cloudfront_mobile: false,
            cloudfront_tablet: false,
            mobile: OnceLock::new(),
            tablet: OnceLock::new(),
        }
    }
}

impl fmt::Debug for MobileDetect {
    /// Names the facts and the length of the User-Agent, never its bytes.
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("MobileDetect")
            .field("user_agent_bytes", &self.user_agent.as_ref().map(Vec::len))
            .field("header_mobile", &self.header_mobile)
            .field("cloudfront_mobile", &self.cloudfront_mobile)
            .field("cloudfront_tablet", &self.cloudfront_tablet)
            .field("mobile", &self.mobile.get().copied())
            .field("tablet", &self.tablet.get().copied())
            .finish()
    }
}

/// PHP's `prepareUserAgent()`: trim, then the first 500 bytes.
fn prepare(bytes: &mut Vec<u8>) {
    let start = bytes
        .iter()
        .position(|byte| !TRIM.contains(byte))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|byte| !TRIM.contains(byte))
        .map_or(start, |end| end + 1);
    let len = (end - start).min(USER_AGENT_LIMIT);
    bytes.copy_within(start..start + len, 0);
    bytes.truncate(len);
}

/// Whether `needle` occurs in `bytes`, as PHP's `strpos() !== false` finds it.
fn contains(bytes: &[u8], needle: &[u8]) -> bool {
    bytes.windows(needle.len()).any(|window| window == needle)
}

/// The one header this crate reads under `name`, if any. Names are compared as PHP compares its
/// `$_SERVER` keys, without regard to case and with `-` and `_` alike.
fn header(name: &str) -> Option<Header> {
    let name = name.as_bytes();
    let mut upper = [0u8; 32];
    if name.len() > upper.len() {
        return None;
    }
    upper[..name.len()].copy_from_slice(name);
    for byte in &mut upper[..name.len()] {
        *byte = match *byte {
            b'_' => b'-',
            other => other.to_ascii_uppercase(),
        };
    }
    let name = &upper[..name.len()];
    if let Some(index) = UA_HEADERS
        .iter()
        .position(|known| known.as_bytes().eq_ignore_ascii_case(name))
    {
        return Some(match index {
            1 => Header::UserAgentAndMobile,
            index => Header::UserAgent(index),
        });
    }
    match name {
        b"ACCEPT" => Some(Header::Accept),
        b"UA-CPU" => Some(Header::UaCpu),
        b"X-WAP-PROFILE"
        | b"X-WAP-CLIENTID"
        | b"WAP-CONNECTION"
        | b"PROFILE"
        | b"X-NOKIA-GATEWAY-ID"
        | b"X-ORANGE-ID"
        | b"X-VODAFONE-3GPDPCONTEXT"
        | b"X-HUAWEI-USERID"
        | b"UA-OS"
        | b"X-MOBILE-GATEWAY"
        | b"X-ATT-DEVICEID" => Some(Header::Mobile),
        b"CLOUDFRONT-IS-MOBILE-VIEWER" => Some(Header::CloudFrontMobile),
        b"CLOUDFRONT-IS-TABLET-VIEWER" => Some(Header::CloudFrontTablet),
        other if other.starts_with(b"CLOUDFRONT-") => Some(Header::CloudFront),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_directive_tags_match_the_php_classes() {
        let tags: Vec<_> = BladeDirective::ALL
            .iter()
            .flat_map(|directive| {
                [
                    directive.opening_tag(),
                    directive.alternating_tag(),
                    directive.closing_tag(),
                ]
            })
            .collect();
        assert_eq!(
            tags,
            [
                "desktop",
                "elsedesktop",
                "enddesktop",
                "handheld",
                "elsehandheld",
                "endhandheld",
                "tablet",
                "elsetablet",
                "endtablet",
                "nottablet",
                "elsenottablet",
                "endnottablet",
                "mobile",
                "elsemobile",
                "endmobile",
                "notmobile",
                "elsenotmobile",
                "endnotmobile",
                "android",
                "elseandroid",
                "endandroid",
                "ios",
                "elseios",
                "endios",
            ]
        );
    }

    #[test]
    fn a_user_agent_is_trimmed_and_cut_as_php_does() {
        assert_eq!(
            MobileDetect::from_user_agent("  x\n ").user_agent(),
            Some(b"x".as_slice())
        );
        assert_eq!(MobileDetect::from_user_agent("0").user_agent(), None);
        assert_eq!(MobileDetect::from_user_agent("").user_agent(), None);
        assert_eq!(
            MobileDetect::from_user_agent(" \t ").user_agent(),
            Some(b"".as_slice())
        );
        // A form feed is not in PHP's list, and the cut can end in LF.
        let long = format!("{}\nbbbbbbbbbb", "a".repeat(499));
        let cut = MobileDetect::from_user_agent(&long)
            .user_agent()
            .unwrap()
            .to_vec();
        assert_eq!(cut.len(), 500);
        assert_eq!(cut[499], b'\n');
        assert_eq!(
            MobileDetect::from_user_agent("\x0Ca").user_agent(),
            Some(b"\x0Ca".as_slice())
        );
    }

    #[test]
    fn debug_output_never_shows_the_user_agent() {
        let text = format!("{:?}", MobileDetect::from_user_agent("Mozilla/5.0 (secret)"));
        assert!(!text.contains("secret"), "{text}");
    }
}
