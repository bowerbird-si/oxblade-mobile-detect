//! Quick start: the README shows this program, and CI builds and runs it.

use std::sync::Arc;

use oxblade::{engine::Environment, loader::MemoryLoader};
use oxblade_mobile_detect::{MobileDetect, blade};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let phone = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";
    let laptop = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

    for user_agent in [phone, laptop] {
        let detect = MobileDetect::from_user_agent(user_agent);
        println!("mobile={} tablet={}", detect.is_mobile(), detect.is_tablet());
    }

    // The PHP package's directives, on a plain oxblade environment.
    let views = MemoryLoader::new().view(
        "greeting",
        "@handheld\nphone\n@elsehandheld\nnot a phone\n@endhandheld\n",
    );
    for user_agent in [phone, laptop] {
        let detector = Arc::new(MobileDetect::from_user_agent(user_agent));
        let environment =
            blade::register(Environment::builder(views.clone()), move || Arc::clone(&detector))?.build();
        print!("{}", environment.render_json("greeting", &serde_json::json!({}))?);
    }
    Ok(())
}
