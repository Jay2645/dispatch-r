# Dispatch-R

Dispatch-R is model railroad control and operations software written in
[Rust](https://www.rust-lang.org/). It aims to do everything
[JMRI](https://www.jmri.org/) does, with an interface designed around the
railroader: run trains, program decoders, control the layout, manage rolling
stock and car forwarding, and let friends drive from their phones.

> **Status: early development.** Nothing is usable yet. For running a
> layout today, [use JMRI](https://www.jmri.org/).

See [docs/VISION.md](docs/VISION.md) for where the project is going,
[docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) for what it must do,
[docs/ROADMAP.md](docs/ROADMAP.md) for what is being built now, and
[CONTRIBUTING.md](CONTRIBUTING.md) for how to work on it.

## Building

Requires a recent stable Rust (installed via [rustup](https://rustup.rs/));
`rust-toolchain.toml` picks the toolchain (the current stable) and its
components.

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

[CONTRIBUTING.md](CONTRIBUTING.md) lists every check a change has to pass.

## Project rules

- No `unsafe` in our own code (`unsafe_code = "forbid"` workspace-wide), apart
  from two narrow exceptions. See [CONTRIBUTING.md](CONTRIBUTING.md) for the
  rule in full.
- Formatting with `cargo fmt`; CI rejects
  [clippy](https://github.com/rust-lang/rust-clippy) warnings.

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](CONTRIBUTING.md)
first, and open an issue before writing anything large.

Please don't copy or translate code from JMRI, [DCC-EX](https://dcc-ex.com/)
firmware or other copyleft projects. Compatibility with their file formats and
protocols is welcome; their source code can't be relicensed here.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.

## How this project is made

Dispatch-R is written with heavy help from AI coding tools (large language
models). A change is reviewed before it becomes part of the project by a
reviewer that did not write it: for work an AI tool wrote, that is normally
another AI reviewer that starts fresh. The project's owner sets its direction
and decides who may publish the work. The documents in this repository are written so
that people can carry the work on without any such tool.
