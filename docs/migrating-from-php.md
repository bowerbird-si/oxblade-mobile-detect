# Migrating from PHP

Maps every `riverskies/laravel-mobile-detect` directive, facade call and Mobile Detect method to its Rust equivalent.

## Directives

Side by side, device branching and rule checks move directly from PHP Blade to oxblade:

```blade
{{-- PHP Blade (riverskies/laravel-mobile-detect) --}}
@mobile
    <a href="{{ $appUrl }}">Open mobile view</a>
@elsemobile
    @if(\MobileDetect::is('AndroidOS'))
        <span>Android tablet</span>
    @endif
@endmobile
```

```blade
{{-- oxblade (oxblade-mobile-detect) --}}
@mobile
    <a href="{{ app_url }}">Open mobile view</a>
@elsemobile
    @if(mobile_detect::is("AndroidOS"))
        <span>Android tablet</span>
    @endif
@endmobile
```

The 24 tags keep their names and meaning, in `.blade.html` views rendered by oxblade. The expressions inside the blocks follow oxblade's rules: `$item` becomes `item`, `@foreach ($items as $item)` becomes `@foreach (item in items)`.

| PHP | Rust |
| --- | --- |
| `@desktop … @elsedesktop … @enddesktop` | the same tags |
| `@handheld … @elsehandheld … @endhandheld` | the same tags |
| `@tablet … @elsetablet … @endtablet` | the same tags |
| `@nottablet … @elsenottablet … @endnottablet` | the same tags |
| `@mobile … @elsemobile … @endmobile` | the same tags |
| `@notmobile … @elsenotmobile … @endnotmobile` | the same tags |
| `@android … @elseandroid … @endandroid` | the same tags; never matches, as in PHP |
| `@ios … @elseios … @endios` | the same tags |

## The facade and the container

| PHP | Rust |
| --- | --- |
| `MobileDetect::isMobile()` in a template | `mobile_detect::is_mobile()` |
| `MobileDetect::isTablet()` in a template | `mobile_detect::is_tablet()` |
| `MobileDetect::is('AndroidOS')` in a template | `mobile_detect::is("AndroidOS")` |
| `app('mobile-detect')` | `oxblade_mobile_detect::laravel::mobile_detect()` |
| `MobileDetect::getFacadeAccessor()`, the binding name `mobile-detect` | none: `mobile_detect()` is a function that returns a copy, not a container binding |
| `new Detection\MobileDetect` | `MobileDetect::from_headers([…])`, or `MobileDetect::from_request(&request)` |
| `config/app.php`: `MobileDetectServiceProvider` | `providers.add(oxblade_mobile_detect::laravel::MobileDetectServiceProvider::new())` |

## The detector

| PHP | Rust |
| --- | --- |
| `new MobileDetect([], $userAgent)` | `MobileDetect::from_user_agent($userAgent)` |
| `new MobileDetect($headers, $userAgent)` | `MobileDetect::from_headers_and_user_agent(headers, userAgent)`: the value wins over the headers' User-Agent |
| `isMobile()` | `is_mobile()` |
| `isTablet()` | `is_tablet()` |
| `is($key)` | `is(key)`: the same rule keys, in any letter case |
| `isAndroidOS()` and the other magic `isXxx()` methods | `is("AndroidOS")` |
| `getUserAgent()` | `user_agent()`, as bytes |
| `checkHttpHeadersForMobile()` | `check_http_headers_for_mobile()` |
| `getUaHttpHeaders()`, `getMobileHeaders()` | `UA_HEADERS`, `MOBILE_HEADERS` |
| `Mobile_Detect::VERSION`, `getScriptVersion()` | `SCRIPT_VERSION` |

## What has no equivalent

- `version()`, `getProperties()`, `prepareVersionNo()` and `mobileGrade()`: not ported.
- The setters (`setUserAgent()`, `setHttpHeaders()`, `setCfHeaders()`, `setDetectionType()`) and the optional arguments of `is()` and `isMobile()`. PHP changes one shared instance; here, build a new detector. `isTablet($userAgent)` uses its User-Agent for that call only.
- `match()` with your own pattern, `getMatchingRegex()`, `getMatchesArray()` and the rule getters. `matching_rules()` names the rules that match.
- The constants of those features (`DETECTION_TYPE_*`, `VER`, `MOBILE_GRADE_*`, `VERSION_TYPE_*`).

The README's "Differences from PHP" lists each one with its reason.
