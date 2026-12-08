![Laravel Rust Fathom](banners/laravel-rust-fathom.png)

# Laravel Rust Fathom

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-fathom?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-fathom/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-fathom/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-fathom/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-fathom?style=flat-square)](LICENSE.md)

[Fathom Analytics script](https://usefathom.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-fathom](https://github.com/jeffersongoncalves/laravel-fathom). The settings live in the same `settings` rows (group `fathom`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-fathom = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_fathom::FathomSettings;

laravel_rust_settings::save(&FathomSettings {
    website_id: Some("ABCDEFG".into()),
    ..FathomSettings::default()
})
.await?;

// in your layout's <head>; "" without a site ID
let fathom = laravel_rust_fathom::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `website_id` | `None` | Fathom site ID. Empty renders nothing. |
| `canonical` | `true` | `false` adds `data-canonical="false"`. |
| `auto` | `true` | Automatic pageview tracking (`data-auto-track`). |
| `spa` | `None` | SPA mode (`auto`, `history`, `hash`). |
| `honor_dnt` | `None` | `true` adds `data-honor-dnt="true"`. |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
