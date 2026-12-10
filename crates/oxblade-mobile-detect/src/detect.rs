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
    /// Builds a detector from a User-Agent value (`new MobileDetect([], $userAgent)`).
    ///
    /// An empty value or `"0"` means no User-Agent, as in PHP.
    pub fn from_user_agent(user_agent: impl AsRef<[u8]>) -> Self {
        let user_agent = user_agent.as_ref();
        Self {
            user_agent: given(user_agent).then(|| prepared(user_agent)),
            ..Self::default()
        }
    }

    /// Builds a detector from HTTP headers and a User-Agent value (`new MobileDetect($headers,
    /// $userAgent)`).
    ///
    /// The value wins over the headers' User-Agent when it is neither empty nor `"0"`. The headers
    /// still decide [`Self::check_http_headers_for_mobile`].
    pub fn from_headers_and_user_agent<'a, V: AsRef<[u8]>>(
        headers: impl IntoIterator<Item = (&'a str, V)>,
        user_agent: impl AsRef<[u8]>,
    ) -> Self {
        let user_agent = user_agent.as_ref();
        let mut detect = Self::from_headers(headers);
        if given(user_agent) {
            detect.user_agent = Some(prepared(user_agent));
        }
        detect
    }

    /// Builds a detector from HTTP headers (`new MobileDetect($headers)`).
    ///
    /// Names are HTTP field names such as `"User-Agent"`, matched without regard to case; a name that
    /// occurs twice keeps its last value, as in a PHP array. Any number of other headers may be
    /// passed: the ones in [`UA_HEADERS`] and [`MOBILE_HEADERS`] and every `CloudFront-*` header are
    /// read, the rest are skipped. Reading costs work in proportion to the headers and memory that
    /// does not: a detector keeps its User-Agent, at most 500 bytes, and three header facts.
    pub fn from_headers<'a, V: AsRef<[u8]>>(headers: impl IntoIterator<Item = (&'a str, V)>) -> Self {
        let mut join = UserAgentJoin::default();
        let mut mobile_header = false;
        let mut accept = None;
        let mut arm = false;
        let mut cloudfront = false;
        let mut cloudfront_mobile = false;
        let mut cloudfront_tablet = false;
        for (name, value) in headers {
            let value = value.as_ref();
            match header(name) {
                Some(Header::UserAgent(index)) => join.slots[index] = Some(Kept::new(value)),
                Some(Header::UserAgentAndMobile) => {
                    join.slots[1] = Some(Kept::new(value));
                    mobile_header = true;
                }
                Some(Header::Accept) => {
                    accept = Some(ACCEPT_MARKS.iter().any(|mark| contains(value, mark.as_bytes())));
                }
                Some(Header::UaCpu) => arm = contains(value, b"ARM"),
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
        let user_agent = match join.finish() {
            Some(user_agent) => Some(user_agent),
            // setUserAgent(): with no User-Agent header, any CloudFront header names the viewer.
            None if cloudfront => Some(b"Amazon CloudFront".to_vec()),
            None => None,
        };
        Self {
            user_agent,
            // checkHttpHeadersForMobile(): a present Accept decides at once, then any mobile
            // header, then Ua-Cpu.
            header_mobile: accept.unwrap_or(mobile_header || arm),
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

/// Whether PHP sees `value` as given (`!empty()`): neither empty nor `"0"`.
fn given(value: &[u8]) -> bool {
    !value.is_empty() && value != b"0"
}

/// PHP's `prepareUserAgent()` on a value: trimmed, then the first 500 bytes, in a vector of that length.
fn prepared(bytes: &[u8]) -> Vec<u8> {
    let start = bytes
        .iter()
        .position(|byte| !TRIM.contains(byte))
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|byte| !TRIM.contains(byte))
        .map_or(start, |end| end + 1);
    bytes[start..start + (end - start).min(USER_AGENT_LIMIT)].to_vec()
}

/// Whether `bytes` holds one PHP's `trim()` would keep.
fn has_byte(bytes: &[u8]) -> bool {
    bytes.iter().any(|byte| !TRIM.contains(byte))
}

/// What is kept of one User-Agent header value while the headers are read: its first 500 bytes, and
/// the 500 bytes from its first byte that is not whitespace, each with whether more that is not
/// whitespace follows. The prepared User-Agent is made of these, whatever the length of the value.
struct Kept {
    /// Whether PHP sees the value as given: neither empty nor `"0"`.
    given: bool,
    /// The value from its first byte: how PHP appends it after another value.
    head: Vec<u8>,
    /// The bytes from the value's first byte that is not whitespace: how PHP starts with it when
    /// no earlier value is given. Empty when every byte is whitespace.
    core: Vec<u8>,
    /// Whether a byte that is not whitespace follows `head`.
    after_head: bool,
    /// Whether a byte that is not whitespace follows `core`.
    after_core: bool,
}

impl Kept {
    fn new(value: &[u8]) -> Self {
        let first = value
            .iter()
            .position(|byte| !TRIM.contains(byte))
            .unwrap_or(value.len());
        let head_end = value.len().min(USER_AGENT_LIMIT);
        let core_end = first.saturating_add(USER_AGENT_LIMIT).min(value.len());
        Self {
            given: given(value),
            head: value[..head_end].to_vec(),
            core: value[first..core_end].to_vec(),
            after_head: has_byte(&value[head_end..]),
            after_core: has_byte(&value[core_end..]),
        }
    }
}

/// The User-Agent headers as PHP joins them (`setUserAgent()`), built to their first 500 bytes.
#[derive(Default)]
struct UserAgentJoin {
    /// One slot per header in [`UA_HEADERS`], with the last value each arrived with.
    slots: [Option<Kept>; UA_HEADERS.len()],
}

impl UserAgentJoin {
    /// The prepared User-Agent: `None` when no User-Agent header is given, and empty when every one
    /// given is whitespace, as PHP then answers `""`.
    fn finish(self) -> Option<Vec<u8>> {
        if self.slots.iter().flatten().all(|kept| !kept.given) {
            return None;
        }
        let mut out = Vec::with_capacity(USER_AGENT_LIMIT);
        let mut started = false;
        // Whether a byte that is not whitespace comes after what `out` holds.
        let mut after = false;
        for kept in self.slots.into_iter().flatten().filter(|kept| kept.given) {
            if !started {
                // trim() drops what comes before the joined string's first byte that is not whitespace.
                if kept.core.is_empty() {
                    continue;
                }
                started = true;
                after = feed(&mut out, &kept.core) || kept.after_core;
            } else {
                // Each value PHP appends is followed by a space.
                after |= feed(&mut out, b" ");
                after |= feed(&mut out, &kept.head) || kept.after_head;
            }
        }
        let end = out
            .iter()
            .rposition(|byte| !TRIM.contains(byte))
            .map_or(0, |end| end + 1);
        let len = if after { out.len() } else { end };
        Some(out[..len].to_vec())
    }
}

/// Appends to `out` what fits before its 500 bytes and says whether a byte that is not whitespace
/// is among those that do not.
fn feed(out: &mut Vec<u8>, bytes: &[u8]) -> bool {
    let taken = (USER_AGENT_LIMIT - out.len()).min(bytes.len());
    out.extend_from_slice(&bytes[..taken]);
    has_byte(&bytes[taken..])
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
        // Longer than every name below. PHP reads any `CloudFront-*` header, however long its name.
        let prefix = &name[..name.len().min(CLOUDFRONT_PREFIX.len())];
        return is_cloudfront(prefix).then_some(Header::CloudFront);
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

/// The start of every `CloudFront-*` name, as [`header`] compares names.
const CLOUDFRONT_PREFIX: &[u8] = b"CLOUDFRONT-";

/// Whether `prefix` is a whole [`CLOUDFRONT_PREFIX`], compared as [`header`] compares: without regard
/// to case and with `-` and `_` alike.
fn is_cloudfront(prefix: &[u8]) -> bool {
    prefix.len() == CLOUDFRONT_PREFIX.len()
        && prefix
            .iter()
            .zip(CLOUDFRONT_PREFIX)
            .all(|(byte, known)| match byte {
                b'_' => *known == b'-',
                byte => byte.to_ascii_uppercase() == *known,
            })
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

    #[test]
    fn a_detector_keeps_the_prepared_user_agent_and_nothing_larger() {
        let long = vec![b'a'; 1 << 16];
        let size = |detect: &MobileDetect| detect.user_agent.as_ref().map(|ua| (ua.len(), ua.capacity()));
        // A later value replaces an earlier one, and no other header is kept.
        let detect = MobileDetect::from_headers([
            ("User-Agent", &long[..]),
            ("User-Agent", &b"iPhone"[..]),
            ("Accept", &long[..]),
            ("Ua-Cpu", &long[..]),
        ]);
        assert_eq!(size(&detect), Some((6, 6)));
        assert_eq!(
            size(&MobileDetect::from_headers([
                ("X-Skyfire-Phone", &long[..]),
                ("Accept", &long[..])
            ])),
            Some((500, 500))
        );
        assert_eq!(size(&MobileDetect::from_user_agent(&long[..])), Some((500, 500)));
        assert_eq!(
            size(&MobileDetect::from_headers_and_user_agent(
                [("Accept", &long[..])],
                &long[..]
            )),
            Some((500, 500))
        );
        assert_eq!(
            MobileDetect::from_headers([("Accept", &long[..])]).user_agent,
            None
        );
    }

    #[test]
    fn a_long_cloudfront_name_still_names_the_viewer() {
        let detect =
            MobileDetect::from_headers([("CloudFront-Viewer-Country-Region-Name", &b"us-east-1"[..])]);
        assert_eq!(detect.user_agent(), Some(b"Amazon CloudFront".as_slice()));
        let other = MobileDetect::from_headers([("CloudFrontish-Viewer-Country-Region-Name", &b"x"[..])]);
        assert_eq!(other.user_agent(), None);
    }

    /// PHP's way, written out: join what is given with a space after each, then trim and cut.
    fn joined(headers: &[(&str, &[u8])]) -> Option<Vec<u8>> {
        let mut last: [Option<&[u8]>; UA_HEADERS.len()] = [None; UA_HEADERS.len()];
        for (name, value) in headers {
            match header(name) {
                Some(Header::UserAgent(index)) => last[index] = Some(value),
                Some(Header::UserAgentAndMobile) => last[1] = Some(value),
                _ => {}
            }
        }
        let mut bytes = Vec::new();
        for value in last.into_iter().flatten() {
            if given(value) {
                bytes.extend_from_slice(value);
                bytes.push(b' ');
            }
        }
        let start = bytes
            .iter()
            .position(|byte| !TRIM.contains(byte))
            .unwrap_or(bytes.len());
        let end = bytes
            .iter()
            .rposition(|byte| !TRIM.contains(byte))
            .map_or(start, |end| end + 1);
        // PHP checks that something was joined before it trims: nothing given is no User-Agent.
        (!bytes.is_empty()).then(|| bytes[start..start + (end - start).min(USER_AGENT_LIMIT)].to_vec())
    }

    #[test]
    fn the_headers_user_agent_is_the_one_php_joins() {
        let (xs, spaces) = (vec![b'x'; 600], vec![b' '; 700]);
        let values: [&[u8]; 10] = [
            b"",
            b"0",
            b" ",
            b"\t\n",
            b"iPhone",
            b"Mozilla/5.0 ",
            b" \0\x0B",
            b"a",
            &xs,
            &spaces,
        ];
        let names = [
            "User-Agent",
            "user-agent",
            "X-Operamini-Phone-Ua",
            "x-operamini-phone-ua",
            "X-Device-User-Agent",
            "X-Original-User-Agent",
            "X-Skyfire-Phone",
            "X-Bolt-Phone-Ua",
            "Device-Stock-Ua",
            "X-Ucbrowser-Device-Ua",
            "Accept",
            "Ua-Cpu",
        ];
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..40_000 {
            let headers: Vec<(String, Vec<u8>)> = (0..next() % 6)
                .map(|_| {
                    let name = names[(next() % names.len() as u64) as usize];
                    let value = values[(next() % values.len() as u64) as usize];
                    (name.to_owned(), value.to_vec())
                })
                .collect();
            let pairs: Vec<(&str, &[u8])> = headers
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_slice()))
                .collect();
            // Each value as its length and its first bytes.
            let shown: Vec<(&str, usize, &[u8])> = pairs
                .iter()
                .map(|(name, value)| (*name, value.len(), &value[..value.len().min(8)]))
                .collect();
            assert_eq!(
                MobileDetect::from_headers(pairs.iter().copied()).user_agent(),
                joined(&pairs).as_deref(),
                "{shown:?}"
            );
        }
    }
}
