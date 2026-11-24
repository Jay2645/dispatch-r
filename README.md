# Dispatch-R

Dispatch-R is model railroad control and operations software written in
Rust. It aims to do everything [JMRI](https://www.jmri.org/) does, with an
interface designed around the railroader: run trains, program decoders,
control the layout, manage rolling stock and car forwarding, and let friends
drive from their phones.

> **Status: early development.** Nothing is usable yet. For running a
> layout today, [use JMRI](https://www.jmri.org/).

See [docs/VISION.md](docs/VISION.md) for goals and planned features.

## Building

Requires a recent stable Rust (installed via [rustup](https://rustup.rs/));
`rust-toolchain.toml` pins the channel and components.

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
```

## Project rules

- No `unsafe` code in this repository (`unsafe_code = "forbid"` workspace-wide).
- Formatting with `cargo fmt`; CI rejects clippy warnings.

## Contributing [![contributions welcome](https://img.shields.io/badge/contributions-welcome-brightgreen.svg?style=flat)](https://github.com/Jay2645/dispatch-r/issues)

Contributions are welcome. Open an issue to discuss larger changes first.

Please don't copy or translate code from JMRI, DCC-EX firmware or other
GPL-licensed projects. Compatibility with their file formats and protocols
is welcome; their source code can't be relicensed here.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
