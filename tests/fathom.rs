use laravel_rust_fathom::{FathomSettings, script};

#[test]
fn renders_the_script_with_its_options() {
    let settings = FathomSettings {
        website_id: Some("ABC\"D".into()),
        canonical: false,
        auto: false,
        spa: Some("history".into()),
        honor_dnt: Some(true),
    };
    assert_eq!(
        script(&settings, Some("n")),
        r#"<script nonce="n" src="https://cdn.usefathom.com/script.js" defer data-site="ABC&quot;D" data-canonical="false" data-spa="history" data-honor-dnt="true" data-auto-track="false"></script>"#
    );
}

#[test]
fn defaults_render_auto_tracking_and_nothing_without_a_site() {
    assert_eq!(script(&FathomSettings::default(), None), "");
    let html = script(
        &FathomSettings {
            website_id: Some("XYZ".into()),
            ..FathomSettings::default()
        },
        None,
    );
    assert!(html.contains(r#"data-site="XYZ" data-auto-track="true""#));
    assert!(!html.contains("canonical") && !html.contains("nonce"));
}
