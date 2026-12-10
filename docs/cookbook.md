# Cookbook

Three recipes for jobs an application ships with: a layout that follows the device, a store link per operating system, and a cache key per device class. `tests/guide.rs` renders and runs each one.

## A layout that follows the device

Render every page from one layout, with a narrower column and a shorter list on a phone.

The templates need the directives registered. In a Laravel for Rust application the provider from [Laravel for Rust](laravel.md) does that. Without it, call `blade::register` as [Getting started](getting-started.md) shows.

The layout, `resources/views/layout.blade.html`:

```blade
<!doctype html>
<html lang="en">
<head>
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>@yield('title')</title>
</head>
<body>
<main class="@handheld narrow @elsehandheld wide @endhandheld">
@yield('content')
</main>
</body>
</html>
```

The page, `resources/views/home.blade.html`:

```blade
@extends('layout')

@section('title', 'Bird sightings')

@section('content')
    <h1>Bird sightings</h1>
    <ul>
    @mobile
        <li>Nearest five today</li>
    @elsemobile
        <li>This week's list</li>
    @endmobile
    </ul>
@stop
```

With an iPhone's User-Agent the page contains:

```html
<main class=" narrow ">
    <h1>Bird sightings</h1>
    <ul>
            <li>Nearest five today</li>
        </ul>
</main>
```

With a laptop's User-Agent it has `<main class=" wide ">` and the line `This week's list`. With an iPad's it has the narrow column and that line: a tablet is handheld, and not a phone.

How it works: `@handheld` is true for every mobile device, a tablet included, and `@mobile` only for a phone. Pick the column width with `@handheld` and the phone-only content with `@mobile`.

The spaces in `class=" narrow "` are the spaces around the tags on that line, and the indentation of the list follows Blade's rule that a tag takes the newline after it and keeps the spaces before it. The fixtures `layout-iphone`, `layout-ipad` and `layout-desktop` hold the same HTML from Laravel.

## A store link per operating system

Show each mobile visitor the store of the operating system, and nothing on a desktop.

The view gets the two links as data, `play_link` and `app_store_link`:

```blade
@if(mobile_detect::is("AndroidOS"))
    <a href="{{ play_link }}">Get it on Google Play</a>
@elseif(mobile_detect::is("iOS"))
    <a href="{{ app_store_link }}">Download on the App Store</a>
@endif
```

With a Pixel's User-Agent it renders `<a href="https://play.google.com/store/apps/details?id=example.birds">Get it on Google Play</a>`, with an iPhone's the App Store link, and nothing with a laptop's.

How it works: `is(key)` asks whether the Mobile Detect rule with that key matches. The package has an `@android` tag, but it never takes its first branch, in PHP as here (see [Directives](directives.md#writing-a-block)), so the helper is the way to branch on Android.

## A cache key per device class

A cached page that was rendered for a phone must not be served to a laptop. Key the cache by the class of device instead of by the whole User-Agent:

```rust
use oxblade_mobile_detect::MobileDetect;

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
```

```rust
assert_eq!(
    device_class("Mozilla/5.0 (iPad; CPU OS 16_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.6 Mobile/15E148 Safari/604.1"),
    "tablet"
);
```

How it works: every phone gives the same class, so one cached copy serves them all. A key built from the whole User-Agent would give every browser version its own copy.

Pitfalls:

- Add every verdict the page uses to the key. A page that also branches on `mobile_detect::is("Bot")` needs that answer in the key too.
- The class comes from one header. The directives also read `Accept`, the fallback User-Agent headers and CloudFront's viewer headers, so a page that renders differently for those needs them in the key. [Laravel for Rust](laravel.md#caching) says why `Vary: User-Agent` is not enough.
