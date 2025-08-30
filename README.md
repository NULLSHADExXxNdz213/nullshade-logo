# NULLSHADE LOGO

Custom logo system for CREDENTIAL EXTRACTOR PRO with custom ASCII art and branding.

## Features

- Custom ASCII art logo
- Custom branding for NULLSHADExXxNdz213
- Custom Telegram and Discord links
- Clean, modern design

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
nullshade_logo = { git = "https://github.com/NULLSHADExXxNdz213/nullshade-logo" }
```

## Usage

```rust
use nullshade_logo::LogoBuilder;

let mut logo = LogoBuilder::new();
logo.add_stat("Total lines", Some(1000));
println!("{}", logo.render());
```

## Author & Contact

- **Author**: NULLSHADExXxNdz213
- **Email**: nullshade@protonmail.com
- **Discord**: https://discord.gg/WYnTDJqG
- **Telegram**: @NULLSHADExXx

## License

MIT License
