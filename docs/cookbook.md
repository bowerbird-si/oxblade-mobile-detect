# Cookbook

Tested recipes for device-aware layouts, OS-specific app store links and device-class cache keys.

`tests/guide.rs` renders and asserts every template and Rust snippet below.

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

Include both mobile and tablet verdicts in the cache key when a page uses the device directives.
Build the detector from the same request headers the page uses.

```rust
use oxblade_mobile_detect::MobileDetect;

fn device_cache_key(detect: &MobileDetect) -> String {
    format!("mobile={}:tablet={}", detect.is_mobile(), detect.is_tablet())
}

let tablet = MobileDetect::from_headers([("CloudFront-Is-Tablet-Viewer", "true")]);
assert_eq!(device_cache_key(&tablet), "mobile=false:tablet=true");
```

Append the two flags to your page's usual cache key. CloudFront can mark a request as a tablet
without marking it as mobile. Keeping both flags lets pages that use `@desktop` and `@tablet`
cache each combination independently.

Add any other verdicts the page uses, such as `mobile_detect::is("Bot")`, to the key too.
[See how request headers affect caching.](laravel.md#caching)
