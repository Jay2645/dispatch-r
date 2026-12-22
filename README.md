# Dispatch-R

Dispatch-R is model railroad control and operations software written in
[Rust](https://www.rust-lang.org/). It aims to do everything
[JMRI(R)](https://www.jmri.org/) does, with an interface designed around the
railroader: run trains, program decoders, control the layout, manage rolling
stock, handle car forwarding, and let friends drive from their phones.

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

[docs/process/checks.md](docs/process/checks.md) lists every check a change has to pass.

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
firmware, or other copyleft projects. While compatibility with their file
formats and protocols is welcome, their source code cannot be relicensed here.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

<!-- vale DispatchR.SerialComma = NO -->
<!-- vale PlainLanguage.Shall = NO -->
<!-- vale PlainLanguage.SimpleWords = NO -->
Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
<!-- vale DispatchR.SerialComma = YES -->
<!-- vale PlainLanguage.Shall = YES -->
<!-- vale PlainLanguage.SimpleWords = YES -->

## How this project is made

**Transparency notice:** Dispatch-R is co-written with the help of
large language models (LLMs), otherwise known as "AI".

Use of these models is controversial. There are multiple reasons why this
project opted to use LLMs to help with its development:

1. [One goal of the project](docs/VISION.md) is that folks can drive a train
   remotely, e.g. a train club can have a member that couldn't make it to a
   show still drive a train on the layout, if they were set up to do so. Remote
   driving needs some level of internet access, which also provides a
   target for attackers and other malicious actors. Sadly, it is the way of the
   world now that to defend against attacker LLMs, you must yourself use
   LLMs to keep your project secure. Security and safety is one of the chief
   concerns of the project, and it goes into everything that gets written - but
   beyond that, there are constant new vulnerabilities and the only way to keep
   up is to have an LLM vet a project's security.
2. Another goal of the project is inclusiveness, which means being fully
   A11Y-compliant, specifically meeting the
   [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/) 2.2 AA standard. A
   project - especially an open-source hobby side project - can easily drift
   away from what makes something inclusive. Things will get missed as the
   project grows, especially without full-time staff. Help from LLMs is valuable
   in both designing for accessibility (considering approaches from their
   training data that others may not know about), as well as enforcing such
   practices by designing, implementing, and enforcing automated tests that meet
   such standards.
3. This project deals with people's data, data that they have had for
   potentially years and years without backups. Someone should not be able to
   install Dispatch-R, point it at their JMRI folder, and have it
   irrecoverably damage or destroy years of JMRI data. We did not create
   JMRI; we are not natively working with JMRI files, and it is possible that
   JMRI interprets a file we changed in a destructive way. While careful human
   code and tests can avoid such a situation, LLMs are fantastic at static
   analysis and are capable of detecting such a situation early during code
   review, thus preventing a disaster from occurring to begin with.
5. Lastly, LLMs can raise the quality bar of the work that goes into
   the project. Raising the quality bar does not mean that you get good results
   by giving a single prompt and saying "go" - to the contrary, a project
   requirement is that a human must be in the loop for LLM outputs. The project
   expects said human to watch what goes into the project and review it
   themselves; that is to say, anything committed cannot be fully "vibe-coded".
   When properly used, reviewed, and policed, code written with the help
   of LLMs is capable of being superior to the results that could be
   produced by either an LLM or a human acting independently.

LLM use is a turn-off for some, and that is a decision which should be
respected. [JMRI](https://www.jmri.org/) is a fantastic, industry-standard
program, and you can do the same things with it. JMRI 5.16 most likely has
no LLM-generated code in it, although the JMRI usergroup is discussing how
they wish to handle future LLM contributions (with a lean towards
accepting them). But JMRI 5.16 is modern, stable, and fully capable, so if
you want to avoid LLMs entirely it is this project's recommendation.

Dispatch-R must be maintainable without the use of LLMs. When something is
committed, it must be done so in a way that LLMs can disappear tomorrow and the
project will still survive and thrive. See [CODE_QUALITY.md](CODE_QUALITY.md)
for details.

The rules for using LLMs in this project are in [AI_POLICY.md](AI_POLICY.md).
