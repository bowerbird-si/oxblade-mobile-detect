//! The compiled rule tables, and the predicates that replace PCRE lookaheads.
//!
//! Translated from Mobile Detect 2.8.47 (MIT licence; its notice is in `NOTICE`).

use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use super::rules::{BROWSERS, OPERATING_SYSTEMS, PHONE, TABLET, UTILITIES};

/// One rule of Mobile Detect, as `rules.rs` holds it.
pub(in crate::detect) struct Rule {
    /// PHP's key, lowercased: what `is($key)` looks up.
    pub(in crate::detect) key: &'static str,
    /// The upstream PCRE pattern, translated.
    pub(in crate::detect) regex: &'static str,
    /// The predicate that replaces the pattern's negative lookahead, if it has one.
    pub(in crate::detect) custom: Option<fn(&[u8], &Aux) -> bool>,
}

/// The patterns the five predicates need.
pub(in crate::detect) struct Aux {
    x11: Regex,
    silk_tail: Regex,
    edgios: Regex,
}

struct CompiledRule {
    key: &'static str,
    regex: Regex,
    custom: Option<fn(&[u8], &Aux) -> bool>,
}

/// Every rule, compiled once. Phone, tablet, OS and browser rules come first, in the order
/// `isMobile()` tries them; the tablet rules are the second group.
pub(super) struct Compiled {
    rules: Vec<CompiledRule>,
    mobile_rules: usize,
    tablet_rules: Range<usize>,
    aux: Aux,
}

static COMPILED: LazyLock<Result<Compiled, regex::Error>> = LazyLock::new(Compiled::compile);

/// The compiled rules. `None` when a table fails to compile: every test is then `false`. A unit test
/// fails first in that case.
pub(super) fn compiled() -> Option<&'static Compiled> {
    COMPILED.as_ref().ok()
}

impl Compiled {
    fn compile() -> Result<Self, regex::Error> {
        let mut rules = Vec::with_capacity(
            PHONE.len() + TABLET.len() + OPERATING_SYSTEMS.len() + BROWSERS.len() + UTILITIES.len(),
        );
        for rule in PHONE
            .iter()
            .chain(TABLET)
            .chain(OPERATING_SYSTEMS)
            .chain(BROWSERS)
        {
            rules.push(CompiledRule::compile(rule)?);
        }
        let mobile_rules = rules.len();
        for rule in UTILITIES {
            rules.push(CompiledRule::compile(rule)?);
        }
        Ok(Self {
            tablet_rules: PHONE.len()..PHONE.len() + TABLET.len(),
            rules,
            mobile_rules,
            aux: Aux {
                x11: Regex::new(r"(?is-u)\bx11\b")?,
                silk_tail: Regex::new(r"(?is-u)Silk/[0-9.]+ like Chrome/[0-9.]+ ")?,
                edgios: Regex::new(r"(?is-u)\bedgios\b")?,
            },
        })
    }

    /// The phone, tablet, OS and browser rules in order, as `matchDetectionRulesAgainstUA()` tries them.
    pub(super) fn matches_mobile(&self, user_agent: &[u8]) -> bool {
        self.rules[..self.mobile_rules]
            .iter()
            .any(|rule| self.matches(rule, user_agent))
    }

    /// The tablet rules, as `isTablet()` tries them.
    pub(super) fn matches_tablet(&self, user_agent: &[u8]) -> bool {
        self.rules[self.tablet_rules.clone()]
            .iter()
            .any(|rule| self.matches(rule, user_agent))
    }

    /// The rule whose key equals `key`, whatever its case, as `matchUAAgainstKey()` finds it.
    pub(super) fn matches_key(&self, key: &str, user_agent: &[u8]) -> bool {
        self.rules
            .iter()
            .find(|rule| rule.key.eq_ignore_ascii_case(key))
            .is_some_and(|rule| self.matches(rule, user_agent))
    }

    /// The key of every rule that matches, in Mobile Detect's order.
    pub(super) fn matching_keys<'a>(&'a self, user_agent: &'a [u8]) -> MatchingKeys<'a> {
        MatchingKeys {
            compiled: self,
            rules: self.rules.iter(),
            user_agent,
        }
    }

    fn matches(&self, rule: &CompiledRule, user_agent: &[u8]) -> bool {
        rule.regex.is_match(user_agent) || rule.custom.is_some_and(|custom| custom(user_agent, &self.aux))
    }
}

/// The keys of the rules that match one User-Agent, in Mobile Detect's order, from [`Compiled::matching_keys`].
pub(in crate::detect) struct MatchingKeys<'a> {
    compiled: &'a Compiled,
    rules: std::slice::Iter<'a, CompiledRule>,
    user_agent: &'a [u8],
}

impl Iterator for MatchingKeys<'_> {
    type Item = &'static str;

    fn next(&mut self) -> Option<Self::Item> {
        self.rules
            .by_ref()
            .find(|rule| self.compiled.matches(rule, self.user_agent))
            .map(|rule| rule.key)
    }
}

impl CompiledRule {
    fn compile(rule: &Rule) -> Result<Self, regex::Error> {
        Ok(Self {
            key: rule.key,
            regex: Regex::new(rule.regex)?,
            custom: rule.custom,
        })
    }
}

/// Every position from `from` where `needle` starts in `bytes`, ignoring ASCII case, in increasing order.
fn starts_from<'a>(bytes: &'a [u8], needle: &'a [u8], from: usize) -> impl Iterator<Item = usize> + 'a {
    (from..=bytes.len()).filter(move |&start| starts_at(bytes, start, needle))
}

/// Every position where `needle` starts in `bytes`, ignoring ASCII case, in increasing order.
fn starts<'a>(bytes: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    starts_from(bytes, needle, 0)
}

/// Whether `needle` occurs in `bytes`, ignoring ASCII case.
fn contains(bytes: &[u8], needle: &[u8]) -> bool {
    starts(bytes, needle).next().is_some()
}

/// Whether `needle` starts at `bytes[at]`, ignoring ASCII case.
fn starts_at(bytes: &[u8], at: usize, needle: &[u8]) -> bool {
    bytes
        .get(at..at + needle.len())
        .is_some_and(|window| window.eq_ignore_ascii_case(needle))
}

/// The start of the last `needle` in `bytes`, ignoring ASCII case.
fn last_start(bytes: &[u8], needle: &[u8]) -> Option<usize> {
    (0..=bytes.len().saturating_sub(needle.len()))
        .rev()
        .find(|&start| starts_at(bytes, start, needle))
}

/// Some `needle` ends after the start of the last `forbidden`: that occurrence has no `forbidden`
/// after it.
fn any_after_last(bytes: &[u8], needle: &[u8], forbidden: &[u8]) -> bool {
    match last_start(bytes, forbidden) {
        None => contains(bytes, needle),
        Some(last) => starts(bytes, needle).any(|start| start + needle.len() > last),
    }
}

/// PCRE: `^(?!.*\bx11\b).*xiaomi.*$`. `xiaomi` occurs, and the whole word `x11` does not.
pub(in crate::detect) fn xiaomi(user_agent: &[u8], aux: &Aux) -> bool {
    contains(user_agent, b"xiaomi") && !aux.x11.is_match(user_agent)
}

/// PCRE: `Android.*Silk/[0-9.]+ like Chrome/[0-9.]+ (?!Mobile)`. `Android` occurs before a
/// `Silk/<digits> like Chrome/<digits> ` sequence that is not followed at once by `Mobile`. A later
/// sequence qualifies when an earlier one is followed by `Mobile`.
pub(in crate::detect) fn kindle(user_agent: &[u8], aux: &Aux) -> bool {
    let Some(android) = starts(user_agent, b"android").next() else {
        return false;
    };
    let android_ends = android + b"android".len();
    aux.silk_tail
        .find_iter(user_agent)
        .any(|tail| tail.start() >= android_ends && !starts_at(user_agent, tail.end(), b"mobile"))
}

/// PCRE: `^.*PadFone((?!Mobile).)*$`. A `PadFone` occurs with no `Mobile` starting after it.
pub(in crate::detect) fn asus_tablet(user_agent: &[u8], _: &Aux) -> bool {
    any_after_last(user_agent, b"padfone", b"mobile")
}

/// PCRE: `Tablet(?!.*PC)`. A `Tablet` occurs with no `PC` starting after it.
pub(in crate::detect) fn generic_tablet(user_agent: &[u8], _: &Aux) -> bool {
    any_after_last(user_agent, b"tablet", b"pc")
}

/// PCRE: `Version((?!\bEdgiOS\b).)*Mobile.*Safari`. A `Version` is followed by a `Mobile` with no
/// whole word `EdgiOS` starting in between, and a `Safari` comes after that `Mobile`. A later
/// `Version` qualifies when an earlier one is blocked.
///
/// One pass: the search for `Mobile` and the cursor over `EdgiOS` only move forward.
pub(in crate::detect) fn safari(user_agent: &[u8], aux: &Aux) -> bool {
    const VERSION: &[u8] = b"version";
    const MOBILE: &[u8] = b"mobile";
    // `.*Safari` holds for the `Mobile` at `at` when the last `Safari` starts after it.
    let Some(last_safari) = last_start(user_agent, b"safari") else {
        return false;
    };
    let mut edgios = aux.edgios.find_iter(user_agent).peekable();
    let mut mobile = None;
    for version in starts(user_agent, VERSION) {
        let from = version + VERSION.len();
        let found = match mobile {
            // No `Mobile` between the previous `Version` and this one, so it is still the first.
            Some(at) if at >= from => Some(at),
            _ => starts_from(user_agent, MOBILE, from).next(),
        };
        let Some(at) = found else {
            // No `Mobile` after this `Version`, so none after a later one either.
            break;
        };
        mobile = Some(at);
        while edgios.peek().is_some_and(|word| word.start() < from) {
            edgios.next();
        }
        let blocked = edgios.peek().is_some_and(|word| word.start() < at);
        if !blocked && last_safari >= at + MOBILE.len() {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_compiles() {
        if let Err(error) = &*COMPILED {
            panic!("a Mobile Detect rule does not compile: {error}");
        }
    }

    #[test]
    fn the_tables_hold_mobile_detects_rules() {
        let compiled = compiled().expect("the tables compile");
        assert_eq!(compiled.rules.len(), 193);
        assert_eq!(compiled.mobile_rules, 29 + 119 + 16 + 22);
        assert_eq!(compiled.tablet_rules, 29..148);
        assert_eq!(compiled.rules[0].key, "iphone");
        assert_eq!(compiled.rules[192].key, "watch");
    }
}
