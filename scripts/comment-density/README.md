# Comment density

`scripts/check-comment-density.py` fails a crate that has far more comments
than comparable open-source crates of its type (requirement PROJ-11). The
lines are drawn from the counts of the comparable crates in `counts.csv`,
and `measure.py` is the script that made the counts.

## What is counted

Lines are counted by [rustloc](https://github.com/arthur-debert/rustloc)
0.29.0, which puts each line in one class:

- **Code:** a line with code on it outside test code. A line of code with a
  trailing `//` comment is code.
- **Tests:** code in `#[cfg(test)]` items (`cfg(all(test, ...))` too) and in
  files under `tests/`. Not counted.
- **Doc comments:** lines that are only `///`, `//!`, `/** */`, or `/*! */`.
- **Other comments:** lines that are only `//` or `/* */`.

On top of rustloc's classes:

- A file of tests only (a `#[cfg(test)] mod tests;` file, or one under
  `tests/`) has its comments left out. rustloc cannot tell the comments of a
  test module written inside an ordinary file from the other comments in
  that file, so those count. Put tests with a note on every byte of a
  captured message in a test file of their own.
- These folders directly inside a crate are left out: `fuzz/` and
  `benches/`, which are test code that rustloc counts as code, `xtask/`,
  which is build tooling, and `vendor/`, which holds other people's code.
- Examples and any file with `@generated` in its first 15 lines are left out.
- Each crate is given two ratios. "Total" is doc and other comment lines
  together per code line. "Other" is other comment lines per code line.

rustloc reads the workspace through `cargo metadata` and can skip files
without saying so. The check lists every tracked `.rs` file of every workspace
crate (outside those left-out folders), and fails as a tool error if
rustloc did not read one of them.

### Why rustloc

Other counters were tried on the same crates.
[tokei](https://github.com/XAMPPRocky/tokei) reports doc comments apart from
its [Rust](https://www.rust-lang.org/) "Comments" figure and cannot leave tests out.
[cargo-warloc](https://github.com/Maximkaaa/cargo-warloc)
leaves test comments out but matches only an exact `#[cfg(test)]`. Both
miscount a file containing the character literal `'"'`, which turned up in
about 3% of the sample's lines; in one crate it hid nearly every doc comment.
rustloc read every such file correctly.

## Limits for each type of crate

A crate's type comes from its name, as the architecture record sets out. A name
ending in `-server` is a server part, and a name ending in `-screens` is a
screens part. The server shell is treated like a `-server` crate, and the web
shell like a `-screens` crate. Anything else is a library: the core, a module's
shared part, or a stand-alone protocol or format crate.

The table gives the limits for each type, in comment lines per line of code. The
check covers crates with 1,000 or more lines of code.

| Type | Total | Other | Other, middle half of comparable crates |
|---|--:|--:|--:|
| Library | 1.0 | 0.18 | 0.02 to 0.08 |
| Server | 0.8 | 0.14 | 0.02 to 0.06 |
| Screens | 0.8 | 0.09 | 0.01 to 0.04 |

Each limit is the usual statistical outlier line of the comparable crates that
have 1,000 or more code lines: the 75th percentile plus one and a half times the
width of the middle half. The limit is rounded. Each crate is weighted by one
over the number of crates its project has in the set, so that one project with
30 crates counts no more than a project with one. The total line is rounded to
one decimal place and the other line to two. `--derive` prints the figures:

    python3 scripts/check-comment-density.py --derive

- The limit for **other** comments comes from the sample crates of the same
  type.
- The **total** line for libraries comes from the library sample. For server
  and screens parts it comes from the server crates in the sample that switch
  on `missing_docs`, because Dispatch-R's crates must document every public
  item and most of the application sample documents almost nothing. No
  screens crate in the sample switches it on, so screens take the server
  figure, and the check's report places a screens crate's total against the
  server figure's middle half too.

Aim for about the middle of the comparable crates' middle half. All comments
together run around 0.3 in published library crates, and library crates aim for
that too.

The lines are rough. With samples this size, a few crates more or less move
them noticeably. They guard against far too many comments, and let a few
lines too many pass.

A crate whose comments are right although over a line is listed in
`EXCEPTIONS` in the check with the reason beside it. Only the project's owner
adds one.

## The comparable crates

Every crate in `counts.csv` was read in full by rustloc and has 1,000 or more
code lines.

- **Library:** published protocol and file-format crates, at the versions in the
  `project` column. They are every model-railroad protocol or format crate, one
  per repository, found on [crates.io](https://crates.io/) on 2026-11-27 (by
  searching for loconet, dcc, nmra, railroad, railway, model railway, marklin,
  z21, lenz, xpressnet, openlcb, lcc, dcc-ex, withrottle, railcom, srcp,
  xtrakcad, cbus, vlcb, and merg). They also include one crate for each of a
  list of other device and bus protocols: the most-downloaded crate that encodes
  or decodes that protocol without doing I/O. Those protocols are Modbus, NMEA
  0183, u-blox UBX, CAN DBC, MIDI, Art-Net, sACN, DMX/RDM, KNX, BACnet, COBS,
  S.Bus, UDS/OBD-II, J1939, Firmata, HDLC, [MQTT](https://mqtt.org/), IEC 60870-5-104, and AX.25.
  Crates under 1,000 code lines were measured but are not in this file.
- **Server and screens:** every crate of every Rust project listed in
  [awesome-selfhosted-data](https://github.com/awesome-selfhosted/awesome-selfhosted-data)
  at commit `11bb4605f128bdf6f759bdbcb4eebb1876349f14`, every app in the "Made
  with" list of [awesome-dioxus](https://github.com/DioxusLabs/awesome-dioxus)
  at `fb514f36b2e3a17c584e79dd7cb9b0587361da30`, and every entry with a source
  link under "Blogs / Websites" in
  [awesome-leptos](https://github.com/leptos-rs/awesome-leptos) at
  `d68e47045eaf3fa9ab6b3a68ce7e4ae8618f9a7e`, as each stood on 2026-11-27. A
  crate is screens if it depends on [Dioxus](https://dioxuslabs.com/),
  [Leptos](https://leptos.dev/), [Yew](https://yew.rs/),
  [Sycamore](https://sycamore.dev/), or [Freya](https://freyaui.dev/), and
  server otherwise. Each project is listed by a number, because many are
  personal sites. 10 projects could not be cloned or read by rustloc at all,
  and 116 crates in 20 others were left out because rustloc did not read
  every file, so rebuilding the sample from the lists gives close figures,
  not the same ones.

## Rebuilding the counts

Put the source of each library crate in one folder and clone each listed
project into another. For each folder, run
`rustloc --by-file --output json <folder> > <counts>/<folder>.json` from
inside the parent folder, leaving the file empty if rustloc fails. Then:

    (echo type,project,documented,code,docs,comments
     python3 scripts/comment-density/measure.py library <crates> <crate counts>
     python3 scripts/comment-density/measure.py apps <projects> <project counts>
    ) > scripts/comment-density/counts.csv

If the figures `--derive` prints change, LIMITS in the check and the figures in
this README change with them, in the same reviewed change. The tests fail until
the two match.

## Upgrading rustloc

The lines were drawn with rustloc 0.29.0's counts. An upgrade is a change of
its own. The tests that count real files have known results, so a version
that counts differently fails them and is noticed; the sample is then counted
again with the new version before the upgrade goes in.
