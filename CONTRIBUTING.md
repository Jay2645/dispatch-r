# Contributing to Dispatch-R

This file is for anyone who works on Dispatch-R, whether a person or an AI
coding agent. It assumes nothing but this repository: every rule is written
out here, and nothing depends on a tool or a note you do not have.

## Where things are

| | |
|---|---|
| [README.md](README.md) | What the project is |
| [docs/VISION.md](docs/VISION.md) | Where it is going, in plain words |
| [docs/requirements.md](docs/requirements.md) | What it must do. Every requirement has an ID. This is the yardstick. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The order it is being built in, and where each piece stands |
| [docs/architecture/](docs/architecture/README.md) | Decision records: how it is built, and why |
| [docs/process/review.md](docs/process/review.md) | How a change is reviewed before it is committed |
| [docs/reference/](docs/reference/README.md) | Descriptions of what JMRI and the protocols do, which matching code is written from |
| `crates/` | The code. One folder per crate. |

Read the vision and the requirements before designing anything a user will
see, and the decision records before changing how the pieces fit together.

## Who decides what

The project's goals are the project's own. They are set by its **owner**:
whoever maintains the repository your change is finally meant for. "The
owner", with nothing after it, always means that person in this file and in
the requirements. The owner of a railroad or a layout is always written out
that way.

If you are working in your own copy and mean to send your work back, you are
free to try anything there. But a change sent back is measured against the
project's requirements, not against what you would have liked them to be. If
you think the goals themselves should change, raise that with the owner first;
do not edit the requirements as part of your change.

## Getting set up

You need a recent stable Rust, installed with [rustup](https://rustup.rs/).
The file `rust-toolchain.toml` picks the toolchain and the extra components
by itself.

```sh
cargo build --workspace
cargo test --workspace
```

Before you call a change finished, all of these must pass. The automatic
checks that run on every change do the same, and also search the code for
`unsafe` as a second guard. They treat every compiler warning as an error, in
the build and the tests as well, so clear any warning these commands print.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p dispatchrr-core --target wasm32-unknown-unknown
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
sh scripts/check-comments.sh
sh scripts/check-plain-text.sh
sh scripts/check-crate-lints.sh
cargo deny check licenses
```

The workspace also promises to build with an older Rust: the version named by
`rust-version` in `Cargo.toml`. Check that with exactly that version, putting
the number from `Cargo.toml` in place of `1.85` below:

```sh
rustup toolchain install 1.85 --profile minimal
cargo +1.85 build --workspace --all-targets --locked
cargo +1.85 test --workspace --locked
```

If a change needs a newer Rust than that, raise `rust-version` in the same
change and say why in the commit message.

(`cargo fmt --all`, without `--check`, fixes the formatting for you. The
`cargo deny` check needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), which
`cargo install cargo-deny` installs. The commands are written for a POSIX
shell; on Windows, run them in Git Bash or WSL.)

## The rules

### Safe Rust

- No `unsafe` in any code we control, and none in any interface we provide.
  The workspace forbids it and the automatic checks look for it.
- Try every safe alternative first: a different crate, a different design, a
  small cost in speed. If you are truly stuck, stop and ask the owner. Never
  add it on your own.
- A dependency may use `unsafe` inside itself. Where two would do, prefer the
  safer one.
- Two deliberate exceptions exist, because a user switches each on knowingly:
  loading plugins, and running user scripts. If either ever needs `unsafe`, it
  goes in a small crate of its own and nowhere else.
- If one of those two ever does need it, its crate does not take the
  workspace's lint settings: it restates them, allows `unsafe` only at named
  places, and is added to the two checks that guard the rule. The path of its
  `Cargo.toml` goes in the `exempt` list in `scripts/check-crate-lints.sh`,
  and the search for `unsafe` in `.github/workflows/ci.yml` leaves it out
  with `--exclude-dir=<the crate's folder name>`.
- No panics in library code: no `unwrap()`, `expect()`, `panic!`,
  `unreachable!`, `todo!`, `unimplemented!` or unchecked indexing outside
  tests. Return an error. Clippy warns about each of these; an `assert!` or
  an arithmetic overflow in library code is for the reviewer to catch.

### Licenses

- The project is licensed `MIT OR Apache-2.0`.
- A dependency must have a permissive license: MIT, Apache-2.0, BSD, ISC,
  Zlib, Unicode or CC0. MPL-2.0 is acceptable if the crate is used unmodified.
  No GPL, LGPL, AGPL or proprietary dependencies. Ask the owner if something
  you need does not fit.
- The list is checked automatically, for every crate in `Cargo.lock`,
  including the ones a dependency pulls in: `deny.toml` holds it, and
  `cargo deny check licenses` fails on anything else. Whoever reviews a change
  looks at any change to `deny.toml`.

### JMRI: match it, never copy it

- Dispatch-R reads and writes JMRI's files, speaks its protocols and matches
  its behavior where that helps users. File formats, protocols, algorithms and
  behavior can be matched freely.
- JMRI's source is under version 2 of the GPL only (with a linking
  exception) and this project is not. So never translate
  JMRI's code line by line, and never copy its structure, comments or text.
  The same goes for DCC-EX's firmware and any other copyleft project.
- The way to work, in two separate steps:
  1. Write down what JMRI does, in your own words: a short specification.
     Draw it from JMRI's help pages, its sample files, its file-format
     definitions, the published protocol specifications, and from running it.
     Reading its source to settle a question is allowed at this step. Describe
     what the program does, not how its classes are arranged, and keep the
     result in `docs/reference/`, where it is reviewed like anything else.
  2. Write the Rust from that specification, with JMRI's source closed.

  It helps if one person does the first step and another the second. One
  person alone does them at different times. Either way, the code is never
  written with JMRI's source open beside it.
- JMRI's data files, such as its decoder definitions, are read while the
  program runs, as outside data. They are never copied into this repository.
- **Work with JMRI.** Before deciding how to save something, look at how JMRI
  will read it, and save it the way that makes the most sense to JMRI.
- To consult JMRI for the first step, clone it somewhere outside this
  repository:
  `git clone --depth 1 https://github.com/JMRI/JMRI.git`. The areas that
  matter most: `java/src/jmri/jmrix/dccpp` (DCC-EX),
  `java/src/jmri/jmrix/loconet` (Digitrax), `java/src/jmri/jmrit/operations`
  (cars, trains, paperwork), `java/src/jmri/jmrit/roster`,
  `java/src/jmri/jmrit/symbolicprog` (decoder programming),
  `java/src/jmri/jmrit/dispatcher`, and `xml/decoders`.

### Real layouts and real data

- Tests and examples use a simulated command station. Never send a command to
  a real layout unless its owner has asked you to.
- Never write to a railroad folder that someone actually uses. Work on a copy
  until its owner says otherwise. Reading it is fine.

### Lean on what already exists

- Before you write a crate, look for one. If a published crate already does
  most of the job, and its license and upkeep are acceptable, use it. Put
  whatever it lacks in a small helper crate on top.
- The same goes for whole features. If an existing program does a job better
  than we would, and has a workable interface, connect to it. Visual
  automation is Node-RED's job, and photos are a photo library's.

### Crates

- Every crate lives in `crates/<name>/`, takes its shared settings from the
  workspace (`*.workspace = true`), and sets `[lints] workspace = true`.
- A crate that is specific to Dispatch-R is named `dispatchrr-<something>`.
- A protocol or a file format gets a stand-alone crate of its own, which knows
  nothing about Dispatch-R and does no I/O, so that anyone can reuse it. It
  has a plain name with no prefix; check that the name is free before you use
  it.
- Anything specific to one manufacturer stays in crates of its own. Nothing
  outside that manufacturer's crates depends on them, apart from the
  program's list of what to include, and the program still builds and runs
  with them left out.
- How the crates fit together is set out in
  [the architecture outline](docs/architecture/0001-architecture-outline.md).

### Comments

The test for any comment: would a competent Rust programmer who knows nothing
about model railroads or JMRI be surprised by this line? If so, say why it is
the way it is. If not, say nothing.

- **Say why, not what.** The code already says what it does. A comment earns
  its place by giving a reason, a limit, a trap, or the unit and range of a
  number.
- **Explain what looks arbitrary.** Much of this code matches the behavior of
  something else: a protocol, a decoder, JMRI. Where a line is odd because the
  outside world is odd, say so and name the source: the section of the
  specification, or what JMRI was seen to do. These are the comments most
  worth writing.
- **Every public item gets a doc comment** (`///`): one sentence on what it is
  for, in the caller's terms. Add what errors it returns, and an example where
  the use is not obvious. Every crate, and every Rust module in it, opens with
  a short paragraph (`//!`) saying what it is for.
- **A private item gets a comment only if it passes the test above.**
- **Keep it short.** If an explanation runs past a dozen lines, it belongs in
  the crate's README or a decision record, with a pointer to it from the code.
- **A test's name says what it proves.** Comment a test only to say where its
  expected values came from, such as a captured message.
- **Leave these out:**
  - a comment that repeats the name or the code in other words;
  - a running commentary of steps ("first we...", "now we...");
  - what the code used to do, who changed it or why it was changed. The
    commit message is the place for that;
  - banners and dividers;
  - code that has been commented out. Delete it;
  - anything copied from JMRI's comments.
- **A comment that is wrong is worse than none.** When you change code, fix or
  delete the comments beside it in the same change.

What is checked for you: a public item with no doc comment, a public function
that can fail with no "Errors" section, a broken link between doc comments
(the compiler, clippy and `cargo doc`), and banners, running commentary,
change stories, commented-out code, empty to-dos and over-long comments
(`scripts/check-comments.sh`, which reads `//` comments only). Whether a
comment says anything useful, and whether it is still true, is for the
reviewer.

### Words a user reads

- Write them in plain, railroader-friendly American English.
- Never write them into the code. Every word a person reads goes in the
  translation files, so the program can be translated.
- The translation files do not exist yet: the tool for them is chosen before
  the first screen is built. Until then, there is no user-facing text to
  write.
- The `Display` and `Debug` text of a type in a library crate is for
  developers and logs, and stays in English in the code. What a user is shown
  comes from the translation files.

### Write for someone who has only this repository

- **No private references.** Nothing you commit may depend on, or refer to
  the contents of, anything that is not in the repository: a plan, a phase or
  step number, a work-package ID, a handoff note, a private file. Not in code,
  not in a comment, not in a document, not in a commit message. (Saying that
  `*.local.md` files exist, as this file does, is fine.)
- **A note about unfinished work says what the goal is.** Not a to-do that
  names some later stage of a plan, but "Not done yet: reading the roster. It
  is needed before a locomotive can be picked from a list."
- **No personal details.** No names of people, no e-mail or network addresses,
  no host names or file paths from someone's computer, nothing about anyone's
  home, club or collection. Use made-up examples.
- Whoever runs a copy of this project keeps their own details and working
  notes in files named `*.local.md`, and in the working folders listed in
  `.gitignore`. Those are never committed.
- `sh scripts/check-plain-text.sh` catches the common slips. It does not catch
  everything; the review does the rest.

### Say what the project does

- Write down what Dispatch-R does and how. Do not write down what it does not
  do, or what was once considered and dropped.
- The one exception: if a reader would expect something and be left wondering
  why it is missing, say so in a sentence, with the reason. A JMRI feature
  that Dispatch-R leaves out is the usual case.

## How a change gets in

1. **Add tests with new logic.** Code for a protocol needs tests built from
   real messages: ones captured from the hardware, or the examples a published
   specification gives.
2. **Run the checks** listed under "Getting set up".
3. **Get it reviewed.** The review is done by someone who did not do the work
   and has not been told what to expect. How to do that, and what the reviewer
   looks for, is in [docs/process/review.md](docs/process/review.md). This
   applies to documents as much as to code.
   - Work done directly in the project's own repository is reviewed before it
     is committed.
   - A change sent in from outside is reviewed as a pull request by the
     owner, who reviews and merges every pull request.
   - If there is truly nobody else to review it, the decision belongs to
     whoever owns the repository you are committing to: the project's own, or
     your own fork of it. If that is not you, do not commit it, and say so
     where they will see it.
4. **Commit** with an imperative summary line and a short body saying why.
5. **Publishing is in the owner's hands.** Do not push to the project's
   repositories unless the owner has asked you to. Before anything is
   published, the commits about to go out are checked the same way as the
   files, messages included: no personal details and no private references.
   (`git log -p` over the unpublished commits shows them.) Whoever pushes for
   the owner pushes the main branch only, as a fast-forward, and never forces
   a push. The repository is mirrored on Tangled, so the same branch is
   pushed there too. If the automatic checks then fail on what was pushed, fix it with
   a new commit.

When the project's direction changes,
[docs/requirements.md](docs/requirements.md) and
[docs/VISION.md](docs/VISION.md) are updated in the same change. A design
decision that affects how the pieces fit together gets a decision record.
Reversing an accepted record is the owner's call: say so and ask.

## Sending a change from outside

Changes from outside are welcome. Please open an issue before you write
anything large, then send your change as a pull request on the project's
repository.

Anything you do contribute is licensed `MIT OR Apache-2.0`, like the rest of
the project, as the README says.
