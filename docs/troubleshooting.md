# Troubleshooting

This page pairs each symptom you can meet with the package with its cause and its fix. The templates and their outputs run in `tests/guide.rs`.

## A tag glued to a word changes the page

Symptom: a tag written right after a letter, a digit or an underscore, such as `<p@handheld>` or `phone@elsehandheld`, is printed as text, or a later block of the same family renders in the wrong place.

Cause: Blade skips a tag at that position, but it does not leave it alone. Blade replaces every tag it scans at the first place where that tag's text occurs after the previous replacement. When `<p@handheld></p>` comes before a real `@handheld` block, the block opens inside the `<p>` tag and the real `@handheld` is printed as text: a phone renders `<p></p>\n@handheld\nA\n` where `A` is the block's content. A glued tag that no real tag precedes, such as an `x@endhandheld` at the end of a block, is printed as text. Laravel and this package render the same: the fixtures `tag-glued-to-word-*` and `closing-tag-glued-to-word-*` hold both outputs.

Fix: put a space, a line break or a bracket before every tag.

Inside a quoted echo the two engines differ: oxblade keeps `{{ "z @endhandheld" }}` as written, where Laravel replaces the tag's text with the block's end. The README's "Differences from PHP" has the case.

## A template does not compile: "expected an expression"

Symptom: rendering fails with oxblade's `Syntax` error, `expected an expression`, at a tag such as `@tablet($x ? 'y' : 'z')`.

Cause: PHP ignores whatever follows a tag. oxblade reads an argument as a Rust expression, and `? :` is PHP.

Fix: remove the argument. `@tablet(true)` compiles and is ignored, as in PHP, but none of the tags takes one.

## `@android` never shows its branch

Cause: the package asks Mobile Detect for a rule named `Android`, and the rule is named `AndroidOS`. PHP behaves the same.

Fix: use the helper:

```blade
@if(mobile_detect::is("AndroidOS"))
    Android
@endif
```

## Every request takes the "not mobile" branch

Symptom: every request renders as a desktop, in tests or in the application.

Cause: the detector is empty. The request carried no User-Agent header, or nothing registered the request's detector: the middleware `AddMobileDetectToRequest` is not in the application, or the view is rendered outside a request.

Fix: send the header in tests, with `app.get("/").header("user-agent", "…")`. Keep the middleware in the application. Where there is no request, such as a queued job, build a detector from the headers you have and pass its answers as view data:

```rust
use oxblade_mobile_detect::MobileDetect;

let detect = MobileDetect::from_headers([("user-agent", user_agent)]);
let is_phone = detect.is_mobile() && !detect.is_tablet();
```

## Quick verdict matrix

If a directive takes an unexpected branch for a tablet or phone, check how the eight families classify each device class:

| Directive | Phone | Tablet | Desktop |
| --- | --- | --- | --- |
| `@desktop` | false | false | true |
| `@handheld` | true | true | false |
| `@mobile` | true | false | false |
| `@notmobile` | false | true | true |
| `@tablet` | false | true | false |
| `@nottablet` | true | false | true |
| `@ios` | iPhone/iPod | iPad | false |
| `@android` | false | false | false |

## `blade:check` rejects `mobile_detect::is()`

Symptom: `cargo run -- blade:check` fails on `{{ mobile_detect::is() }}`.

Cause: the helper takes a rule key, and the checker knows it.

Fix: pass the key: `{{ mobile_detect::is("iPhone") }}`. `mobile_detect::is_mobile()` and `mobile_detect::is_tablet()` take none.

## A phone is a desktop behind a proxy

Symptom: requests through a proxy or a CDN are detected as desktops, although the browsers are phones.

Cause: the origin does not receive the `User-Agent` header. Mobile Detect then falls back to `CloudFront-Is-Mobile-Viewer` and `CloudFront-Is-Tablet-Viewer`, which also have to reach the origin.

Fix: make the proxy forward `User-Agent` to the origin. See [Detection](detection.md#what-is-read) for the headers that count.
