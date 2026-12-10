# Getting started

This page adds oxblade-mobile-detect to a program and renders a first template with it. The detector alone needs only the crate; the directives need oxblade.

## Add the crate

Until the first release, point Cargo at the repository:

```toml
[dependencies]
oxblade = "0.5"
oxblade-mobile-detect = { git = "https://github.com/bowerbird-si/oxblade-mobile-detect" }
serde_json = "1"
```

## Detect a device

Give a User-Agent to `MobileDetect` and ask it what the device is:

```rust
use oxblade_mobile_detect::MobileDetect;

let phone = MobileDetect::from_user_agent(
    "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
);

assert!(phone.is_mobile());
assert!(!phone.is_tablet());
assert!(phone.is("iPhone"));
```

With the whole header set of a request, use `from_headers` and pass the names and values as they arrived. [Detection](detection.md) explains what is read.

## Use the directives

Register the directives on an oxblade environment and give a way to fetch the request's detector:

```rust
use std::sync::Arc;

use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_mobile_detect::{MobileDetect, blade};

let views = MemoryLoader::new().view("greeting", "@handheld\nphone\n@elsehandheld\nnot a phone\n@endhandheld\n");
let detector = Arc::new(MobileDetect::from_user_agent(
    "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1",
));

let environment = blade::register(Environment::builder(views), move || Arc::clone(&detector))?.build();
assert_eq!(environment.render_json("greeting", &serde_json::json!({}))?, "phone\n");
```

The closure runs each time a template asks for the device. Build the environment once and reuse it.

A tag that is followed by a line break takes the line break with it, as in Laravel: the template above renders `phone` and one line break, or `not a phone` and one line break.

`blade::register` returns oxblade's error when one of the 24 tag names is already taken as a block's closing tag.

## Next

In a Laravel for Rust application the provider does the registration for you: see [Laravel for Rust](laravel.md).
