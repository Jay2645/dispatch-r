# Dispatch-R: notes for coding agents

Dispatch-R is model railroad control and operations software in Rust: a
from-scratch reimagining of [JMRI](https://www.jmri.org/) with a
railroader-first UI. Read [docs/VISION.md](docs/VISION.md) before designing
anything user-facing.

The first command station to support is **DCC-EX**.

## Hard rules

- **No `unsafe`.** The workspace sets `unsafe_code = "forbid"` and CI greps for
  it. Try every safe alternative (a different crate, a different design,
  accepting a small performance cost) before even proposing unsafe. If you are
  truly stuck, stop and ask the owner; never add it on your own. Dependencies may use
  unsafe internally.
- **License: GPL-3.0-or-later.** New dependencies must be GPL-3-compatible
  (MIT, Apache-2.0, BSD, MPL-2.0, LGPL, GPL-3 are fine; GPL-2.0-*only* and
  proprietary are not).
- **JMRI compatibility is a goal; JMRI code is off limits.** Dispatch-R
  should read and write JMRI's files (roster, panels, operations, decoder
  definitions), speak the same protocols (WiThrottle, JSON server) and match
  JMRI's behavior where that helps users. All of that is fine: file formats,
  protocols, algorithms and behavior are not copyrightable.
  What is not fine: JMRI is GPL-2.0-only, which can't be combined with this
  repo's GPL-3. So never translate JMRI source line by line or copy its
  structure, comments or text. Read JMRI to understand *what* it does, then
  write idiomatic Rust from that understanding. Prefer primary specs (DCC-EX
  docs, LocoNet PE spec, NMRA standards) and JMRI's own sample files and test
  data as the source of truth. Read JMRI data files (e.g. `xml/decoders`) at
  runtime as external data; don't vendor them into this repo.
  (Pending the owner's final call on licensing, see "Open decisions".)
- **No real hardware by default.** Tests and examples use simulated command
  stations. Never send commands to a real layout unless the owner asks.
- No panics in library code: no `unwrap()`/`expect()` outside tests (clippy
  warns), and return errors instead.

## Layout

```
Cargo.toml              workspace root: shared package metadata + lints
crates/
  dispatch-core/        domain model: no I/O, no async, no UI; must build for wasm32
docs/
  VISION.md             goals, principles, feature list (the "what")
  reference/            notes about JMRI and protocols (the "prior art")
```

The 2023 Tauri 1 + Yew prototype was removed; it is in git history at
`36384c9` if ever needed.

New crates go in `crates/<name>/`, inherit `[workspace.package]` fields with
`*.workspace = true`, and set `[lints] workspace = true`.

## Commands

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

All three must be clean before calling work done (CI runs the same). Add tests
alongside new logic; protocol code needs tests built from real captured
message examples.

## Reference material

- JMRI source: shallow clone path is in `CLAUDE.local.md` (machine-specific),
  else `git clone --depth 1 https://github.com/JMRI/JMRI.git` outside this
  repo. Key areas: `java/src/jmri/jmrix/dccpp` (DCC-EX),
  `java/src/jmri/jmrix/loconet` (Digitrax), `java/src/jmri/jmrit/operations`
  (car forwarding and manifests), `java/src/jmri/jmrit/roster`,
  `java/src/jmri/jmrit/symbolicprog` (decoder programming),
  `java/src/jmri/jmrit/dispatcher`, `xml/decoders` (decoder definitions).

## Working style

- The owner prefers a clear recommendation over a list of options.
- Keep the domain model (`dispatch-core`) free of transport and UI concerns so
  it can run in the server and the browser.
- Write user-facing text in plain, railroader-friendly American English.
- Commit only when asked. Commit messages: imperative summary line, then a
  short body explaining why.

## Open decisions

- Licensing: keep GPL-3.0-or-later with clean reimplementation (current
  rule), or relicense to GPL-2.0-only to allow direct ports of JMRI code.
  The owner is deciding.
- The architecture (server + web UI, desktop shell, crate split) is decided in
  a decision record before the code. Don't pre-empt it.
