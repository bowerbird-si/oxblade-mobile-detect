# Directives

This page lists the eight directive families of the PHP package, what each one tests, and the helpers that go with them: the same tags, with the same meaning as in PHP.

## The eight families

Every family has an opening tag, an alternating tag and a closing tag:

| Opening | Alternating | Closing | The first branch renders when |
| --- | --- | --- | --- |
| `@desktop` | `@elsedesktop` | `@enddesktop` | the device is not mobile |
| `@handheld` | `@elsehandheld` | `@endhandheld` | the device is mobile, tablets included |
| `@tablet` | `@elsetablet` | `@endtablet` | the device is a tablet |
| `@nottablet` | `@elsenottablet` | `@endnottablet` | the device is not a tablet |
| `@mobile` | `@elsemobile` | `@endmobile` | the device is mobile and not a tablet |
| `@notmobile` | `@elsenotmobile` | `@endnotmobile` | the device is not mobile, or is a tablet |
| `@android` | `@elseandroid` | `@endandroid` | never: see below |
| `@ios` | `@elseios` | `@endios` | the rule `iOS` matches: iPhone, iPod, iPad |

`@handheld` is `isMobile()`. By the rules a tablet counts as mobile too, so an iPad takes the first branch of `@handheld` and of `@tablet`, and the second branch of `@mobile`. The two verdicts are independent: with only `CloudFront-Is-Tablet-Viewer: true` and no User-Agent, the device is a tablet and not mobile, so `@tablet` and `@notmobile` render their first branch and `@handheld` its second.

## Writing a block

The alternating tag is optional:

```blade
@handheld
    <img src="/img/small.jpg" alt="">
@elsehandheld
    <img src="/img/large.jpg" alt="">
@endhandheld
```

```blade
@tablet
    <span class="layout-wide"></span>
@endtablet
```

The tags follow Blade's rules for whitespace and position. After a tag on its own line, the newline that follows the tag goes away. Never write a tag right after a letter, a digit or an underscore (`phone@elsehandheld`): Blade does not scan it there, and it can still change the page (see [Troubleshooting](troubleshooting.md#a-tag-glued-to-a-word-changes-the-page)). Blocks nest, and a loop can hold a block:

```blade
@foreach (item in items)
    @mobile
        <li>{{ item.title }}</li>
    @elsemobile
        <li>{{ item.title }} ({{ item.year }})</li>
    @endmobile
@endforeach
```

Because every closing tag is a plain `endif`, any `@end…` tag of this package closes any of its opening tags, and Blade's own `@else` and `@elseif (...)` work inside the blocks, as they do in PHP.

`@android` never takes its first branch. In PHP the same is true: the package asks Mobile Detect for the rule `Android`, and the rule is called `AndroidOS`. To branch on Android, use the helper:

```blade
@if(mobile_detect::is("AndroidOS"))
    Android
@endif
```

## Helpers

Three helpers are registered with the directives, each typed for `blade:check`. They are the template form of PHP's `MobileDetect` facade:

| Helper | Answers |
| --- | --- |
| `mobile_detect::is_mobile()` | `true` when the device is mobile, tablets included |
| `mobile_detect::is_tablet()` | `true` when the device is a tablet |
| `mobile_detect::is("iPhone")` | `true` when the rule with that key matches |

The rule keys are Mobile Detect's, in any letter case. [Detection](detection.md#rule-keys) says where to find them.

## Arguments on a tag

PHP ignores whatever follows a tag. oxblade reads the argument's source, so a PHP expression that is not also a Rust expression (`array('a' => 1)`, `$x ? 'y' : 'z'`) is a compile error. Leave the arguments out: none of these tags takes one.
