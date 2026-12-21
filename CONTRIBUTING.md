# Contributing to Dispatch-R

This file is for anyone who works on Dispatch-R, whether a person or an AI
coding agent. It assumes nothing but this repository: every rule is written
out in the repository, and nothing depends on a tool or a note you do not have.

## Where things are

| | |
|---|---|
| [README.md](README.md) | What the project is |
| [docs/VISION.md](docs/VISION.md) | Where it is going, in plain words |
| [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) | What it must do. Every requirement has an ID. This is the yardstick. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The order it is being built in, and where each piece stands |
| [docs/architecture/](docs/architecture/README.md) | Decision records: how it is built, and why |
| [docs/process/review.md](docs/process/review.md) | How a change is reviewed before it is committed |
| [AI_POLICY.md](AI_POLICY.md) | How LLMs may be used here |
| [AGENTS.md](AGENTS.md) | Extra instructions for LLM coding agents |
| [docs/reference/](docs/reference/README.md) | Descriptions of what [JMRI](https://www.jmri.org/) and the protocols do, which matching code is written from |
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

You need a recent stable [Rust](https://www.rust-lang.org/), installed with
[rustup](https://rustup.rs/). The file `rust-toolchain.toml` picks the
toolchain and the extra components by itself.

```sh
cargo build --workspace
cargo test --workspace
```

## AI/LLM Policy

The project allows LLMs to be used, in a responsible way.
[AI_POLICY.md](AI_POLICY.md) says what that means, and how LLM agents send
their work in.

## The rules

How the code itself should read, be tested, and be commented is in
[CODE_QUALITY.md](CODE_QUALITY.md). The rules below are about safety,
licenses, and what may be committed.

### Protected code

Three kinds of code are protected: the emergency stop's path from button to
command station, the code allowed to use `unsafe` (see below), and the checks
that decide who may do what. A change to protected code is made only for a task
that names it, and is tested against the case that must be refused as well as
the one that must work. The emergency stop, the sign-in checks, the permission
checks, and either exception to the no-unsafe rule get the closest reading of
all in review. AI coding agents may not edit protected files unless their task
names them. When that code exists, its paths are added as deny rules to
`.claude/settings.json` and listed there.

### Safe Rust

- No `unsafe` in any code we control, and none in any interface we provide.
  The workspace forbids it and the automatic checks look for it.
- Try every safe alternative first: a different crate, a different design, a
  small cost in speed. If you are truly stuck, stop and ask the owner. Never
  add it on your own.
- A dependency may use `unsafe` inside itself. Where two would do, prefer the
  safer one.
- Loading plugins and running user scripts are the two exceptions, because a
  user has to switch each one on. If either ever needs `unsafe`, that code
  goes in a small crate of its own and nowhere else.
- If one of those two ever does need it, its crate does not take the
  workspace's lint settings: it restates them, allows `unsafe` only at named
  places, and is added to the two checks that guard the rule. The path of its
  `Cargo.toml` goes in the `exempt` list in `scripts/check-crate-lints.sh`,
  and the search for `unsafe` in `.github/workflows/ci.yml` leaves it out
  with `--exclude-dir=<the crate's folder name>`.
- No panics in library code: no `unwrap()`, `expect()`, `panic!`,
  `unreachable!`, `todo!`, `unimplemented!`, or unchecked indexing outside
  tests. Return an error. Clippy warns about each of these; an `assert!` or
  an arithmetic overflow in library code is for the reviewer to catch.

### Licenses

- The project is licensed `MIT OR Apache-2.0`.
- A dependency must have a permissive license: MIT, Apache-2.0, BSD, ISC,
  Zlib, Unicode, or CC0. MPL-2.0 is acceptable if the crate is used unmodified.
  No GPL, LGPL, AGPL, or proprietary dependencies. Ask the owner if something
  you need does not fit.
- Fonts shipped with Dispatch-R may also be under the
  [SIL Open Font License](https://openfontlicense.org/) 1.1, used unmodified.
- The list is checked automatically, for every crate in `Cargo.lock`,
  including the ones a dependency pulls in: `deny.toml` holds it, and
  `cargo deny check licenses` fails on anything else. Whoever reviews a change
  looks at any change to `deny.toml`.
- Tools used only while developing, never shipped or linked into
  Dispatch-R (the screen check's Node packages, for example), may carry any
  open-source license. One exception is named: the `sentry` package, under
  the source-available FSL-1.1-Apache-2.0 license, which Lighthouse brings
  in for its crash reports. The CI checks the Node packages' licenses
  against the list in `tools/screen-check/lint/.licensee.json` and fails on
  anything else.
- A new dependency needs a reason in the change's description, and a look
  at the crate itself: that it really exists under that exact name (not a
  look-alike), is maintained, and is widely used. `cargo deny` also checks
  known security advisories and where crates come from.

### JMRI: match it, never copy it

JMRI's code is GPL version 2 (with a linking exception, which does not
apply to us because we never link JMRI), and its website and documentation
are CC BY-SA 4.0. We copy neither of them: descriptions of how JMRI behaves
are written in our own words.

JMRI's maintainers have said that its decoder definitions and signal system
definitions may be converted into Dispatch-R's own formats and shipped under
this project's license, with credit. So every file whose content comes from
JMRI starts with a short comment, in that file's own comment form, saying
that the original content comes from JMRI (jmri.org), and the documentation
credits JMRI® next to the licensing information. JMRI's XML schemas may be
used to check files we write in JMRI's formats.

- Dispatch-R reads and writes JMRI's files, speaks its protocols, and
  matches its behavior where that helps users. File formats, protocols,
  algorithms, and behavior can be matched freely.
- JMRI's source is under version 2 of the GPL only (with a linking exception)
  and this project is not. So never translate code line by line from JMRI,
  [DCC-EX](https://dcc-ex.com/)'s firmware, or any other copyleft project, and
  never copy their structure, comments, or text.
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
- JMRI's original files, such as its decoder definitions, are never copied
  into this repository. Definitions converted from them follow the credit
  rule above.
- **Work with JMRI.** Before deciding how to save something, look at how JMRI
  will read it, and save it the way that makes the most sense to JMRI.
- To consult JMRI for the first step, clone it somewhere outside this
  repository:
  `git clone --depth 1 https://github.com/JMRI/JMRI.git`. The areas that
  matter most: `java/src/jmri/jmrix/dccpp` (DCC-EX),
  `java/src/jmri/jmrix/loconet` ([Digitrax](https://www.digitrax.com/)),
  `java/src/jmri/jmrit/operations` (cars, trains, paperwork),
  `java/src/jmri/jmrit/roster`, `java/src/jmri/jmrit/symbolicprog` (decoder
  programming), `java/src/jmri/jmrit/dispatcher`, and `xml/decoders`.

### Real layouts and real data

- Tests and examples use a simulated command station. Never send a command to
  a real layout unless its owner has asked you to.
- Never write to a layout folder that someone actually uses. Work on a copy
  until its owner says otherwise. Reading it is fine.
- Never lose work. Before deleting, overwriting, or moving anything, make sure
  it is committed or backed up, and know how to undo the step. A script or
  command that changes files or settings offers a dry run (`--dry-run`) that
  shows what it would do, and the dry run goes first. Check that a change
  did what it should before calling it done.
- Backups go outside the repository, in the folder beside it named after it
  with "-backups" on the end, so they can
  never be committed. After every commit, a hook removes backups older than
  14 days, but only while no tracked file has an uncommitted change and every
  commit made before the backup is already on a remote; `sh scripts/clean-backups.sh`
  lists what it would remove. Copies of files git never tracks are not kept
  past 14 days, so those rely on the computer's own backups. Each backup is
  a new folder of its own whose name gives the date and what it protects;
  adding to an old folder keeps it alive, and a file left loose in the backups
  folder is never removed.

### Lean on what already exists

- Before you write a crate, look for one. If a published crate already does
  most of the job, and its license and upkeep are acceptable, use it. Put
  whatever it lacks in a small helper crate on top. An exception is if a crate
  has a known security flaw that would make it dangerous to use (temporary
  mitigations away from such insecure crates are okay), or if it leans heavily
  on `unsafe` for little gain compared to writing something ourselves.
- If an existing program does a whole feature's job better than we would and has
  a workable interface, connect to it instead of building the feature. Visual
  automation is [Node-RED](https://nodered.org/)'s job, and photos are a photo
  library's.

### Crates

- Every crate lives in `crates/<name>/`, takes its shared settings from the
  workspace (`*.workspace = true`), and sets `[lints] workspace = true`.
- A crate that is specific to Dispatch-R is named `dispatchrr-<something>`.
- A protocol or a file format gets a stand-alone crate of its own, which does
  not depend on Dispatch-R and does no I/O, so that anyone can reuse it. It
  has a plain name with no prefix; check that the name is free before you use
  it. A name never uses another project's trademark as if it were our own
  brand: no crate, module, file, or screen named after JMRI or
  [DecoderPro](https://www.jmri.org/help/en/html/apps/DecoderPro/index.shtml).
  Saying what something works with ("reads and writes JMRI folders") is
  fine.
- Anything specific to one manufacturer stays in crates of its own. Nothing
  outside that manufacturer's crates depends on them, apart from the
  program's list of what to include, and the program still builds and runs
  with them left out.
- How the crates fit together is set out in
  [the architecture outline](docs/architecture/0001-architecture-outline.md).

### Words a user reads

- Write them in plain, railroader-friendly American English.
- Never write them into the code. Every word a person reads goes in the
  translation files, so the program can be translated.
- [Decision record 0002](docs/architecture/0002-translation.md) says where
  the translation files go and how their keys are named.
- The `Display` and `Debug` text of a type in a library crate is for
  developers and logs, and stays in English in the code. What a user is shown
  comes from the translation files.

### Write for someone who has only this repository

- **No private references.** Nothing you commit may depend on, or refer to
  the contents of, anything that is not in the repository: a plan, a phase
  number, a step number, a work-package ID, a handoff note, a private file.
  Not in code, not in a comment, not in a document, not in a commit message.
  (Saying that `*.local.md` files exist, as this file does, is fine.)
- **A note about unfinished work says what the goal is.** Not a to-do that
  names some later stage of a plan, but "Not done yet: reading the roster. It
  is needed before a locomotive can be picked from a list."
- **Link other projects.** The first time a document names another project,
  it links to that project's website or its GitHub repository, or both.
- **No personal details.** No names of people and no e-mail or network
  addresses. No host names or file paths from someone's computer, and nothing
  about anyone's home, club, or collection. Use made-up examples.
- Whoever runs a copy of this project keeps their own details and working
  notes in files named `*.local.md`, and in the working folders listed in
  `.gitignore`. Those are never committed.
- `sh scripts/check-plain-text.sh` catches the common slips. Where the owner
  keeps a private list of words (names, places, addresses; one per line below
  a line holding only `---`) in `docs/process/private-terms.local.md`, or in
  the file named by `DISPATCH_R_PRIVATE_TERMS`,
  `python3 scripts/check-private-terms.py` refuses any of them in a file or
  a file name. Run it yourself before you commit, since the automatic
  checks do not have your list. Neither catches everything; the review does
  the rest.
- **Everything is written for someone who does not have access to an LLM.**
  This is not an afterthought; it is the primary way of writing things in this
  repository. LLMs are the special case, and by default everything is focused
  on humans and is human-centric. LLM-specific instructions go in LLM-specific
  files, and stay out of the way of humans. The default configuration is for
  humans, and LLMs do special configuration for their setup.

### Say what the project does

- Write down what Dispatch-R does and how. Do not write down what it does not
  do, or what was once considered and dropped.
- The one exception: if a reader would expect something and be left wondering
  why it is missing, say so in a sentence, with the reason. A JMRI feature
  that Dispatch-R leaves out is the usual case.
- **One current answer.** When something changes, edit the text that states
  it, in every document that states it, so that no two passages disagree.
  Never keep the old text beside a note that it was replaced: git history
  keeps it. A pre-commit check catches the usual wording of such notes.

### Write for accessibility

- Inclusiveness is a core goal of the project. Nothing (except security)
  comes before inclusiveness. Something that looks good but fails to meet
  proper standards is not acceptable.
- Source code, documentation,
  mockups, and public-facing artifacts must all be written to the
  [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/) 2.2 AA standard
  where possible.
- WCAG is built on the **POUR** principles, as part of
  [A11Y](https://www.continualengine.com/blog/what-is-a11y/):
    - **Perceivable**: Content must be detectable by all users
    - **Operable**: Interface must be usable via multiple input methods
    - **Understandable**: The information and user interface should be easy
      to comprehend, using clear language, logical structure, and consistent
      design patterns
    - **Robust**: Digital content should be compatible with a wide range of
      browsers, devices, and assistive technology, ensuring it remains
      accessible even as technology evolves
- As this applies down to our source code, it means that every source file
  should be easy and clear to understand (this does not mean it is heavily
  commented), well-structured, and organized.
- The output of that source code must also be easy and clear to understand,
  well-structured, and organized.
- The
  [A11Y Project provides a checklist that should be followed.](https://www.a11yproject.com/checklist/)

## How a change gets in

1. **Try every screen you change on a phone-sized screen, a desktop one,
   and the tablet and narrow-window sizes in between** (at least 320, 360, 390,
   412, 600, 768, 1024, 1280, and 1920 pixels wide). Try each one in both
   looks and in both light and dark (a browser's device toolbar is enough),
   with every menu, list, picker, and dialog on it opened and every hover and
   selected state tried, in each of the three major browser engines:
   Chromium, Gecko (Firefox), and WebKit (Safari). Where no browser of an
   engine is installed, [Playwright](https://playwright.dev/)'s builds stand
   in: after the screen check's setup (its README), run
   `python -m playwright install firefox webkit`, then
   `python -m playwright open -b webkit --viewport-size "390, 844" <page>`
   (or `-b firefox`, and any size). Nothing may be cut off, scroll
   sideways, sit on top of something else, or be hard to read, at any of
   those sizes. `tools/screen-check` runs these checks, and more, on a page
   for you; its README says how. Not done yet: running it in Gecko and
   WebKit, which ACC-12 needs so that every screen is checked in all three
   engines; it runs in Chromium only. Screens use only web features that
   are Baseline "widely available" (ACC-12);
   [MDN](https://developer.mozilla.org/) shows each feature's Baseline
   status, and the screen check does not lint for it yet. When a person
   finds a screen problem the checker missed, the fix includes a new check,
   or a sharper one, that would have caught it, so the same mistake cannot
   come back unnoticed.
2. **Add tests with new logic.** Code for a protocol needs tests built from
   real messages: ones captured from the hardware, or the examples a published
   specification gives. Every bug fixed comes with a test that fails
   without the fix; a screen problem gets its check in `tools/screen-check`.
   `CODE_QUALITY.md` says what makes a test worth having.
3. **Let the checks run.** The checks in `docs/process/checks.md` run by
   themselves on every pull request and every push to main, the slower ones
   nightly. You run two yourself: the screen check in step 1, and
   `python3 scripts/check-private-terms.py` if you keep a private word list.
   Checks earn their keep: the ones run on every change finish in
   about 20 minutes, and a check that has caught nothing in about 50 changes
   is reviewed and dropped unless it guards safety. So that catches
   can be counted, each one is noted where the fix is recorded: in the pull
   request, or, for work committed directly, in one line of the commit
   message ("Caught by: check-comments"). That line is a note about a tool,
   not a review result.
   Where an established, maintained checker already does a job
   ([axe](https://github.com/dequelabs/axe-core) for accessibility, and clippy
   and [ruff](https://docs.astral.sh/ruff/) for code), use it rather than
   writing our own; our own checks cover only what is particular to this
   project.
4. **Get it reviewed.** The review is done by someone who did not do the work
   and has not been told what to expect. How to do that, and what the reviewer
   looks for, is in [docs/process/review.md](docs/process/review.md). Documents
   are reviewed in the same way as code.
   - Work done directly in the project's own repository is reviewed before it
     is committed.
   - Work done by an LLM agent also goes in as a pull request, which a person
     reviews and merges ([AI_POLICY.md](AI_POLICY.md)).
   - A change sent in from outside is reviewed as a pull request by the
     owner, who reviews and merges every pull request.
   - If there is truly nobody else to review it, the decision belongs to
     whoever owns the repository you are committing to: the project's own, or
     your own fork of it. If that is not you, do not commit it, and say so
     where they will see it.
5. **Commit** with an imperative summary line and a short body saying why.
   Keep each change small and about one thing: at most 400 changed lines,
   tests included, and one pull request per change. Only the owner can let a
   bigger change through. A change much larger than
   its purpose needs is a warning sign, and is split or trimmed before it goes
   in. Everyone who has their name
   on the commit is responsible for that code. Just because an LLM authored a
   commit does not mean that the human who prompted the LLM is excused from
   knowing what the commit does; the human must be able to fully explain each
   commit and the reasoning behind it, in detail. Each change must leave the
   code better than before, not merely no worse. "Done" means the thing was
   run and used the way a person would use it, not only that the checks pass.
6. **Publishing is in the owner's hands.** Do not push to the project's
   repositories unless the owner has asked you to. An LLM agent pushes only
   a branch of its own to GitHub and opens a pull request from it; a person merges it
   into the main branch. Before anything is published, the commits about to
   go out are checked the same way as the files, messages included: no
   personal details and no private references. (`git log -p` over the
   unpublished commits shows them.) Whoever pushes the main branch does it
   as a fast-forward and never forces a push. The repository is mirrored on
   [Tangled](https://tangled.org/): after each merge, the same main branch
   is pushed there too, unchanged, so the two stay the same. An LLM agent
   normally makes that push; with no agent at work, whoever merged makes it.
   If the automatic checks then fail on what was pushed, fix it with a new
   commit.

When the project's direction changes,
[docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) and
[docs/VISION.md](docs/VISION.md) are updated in the same change. A design
decision that affects how the pieces fit together gets a decision record.
Reversing an accepted record is the owner's call: say so and ask.

## Sending a change from outside

Changes from outside are welcome. Please open an issue before you write
anything large, then send your change as a pull request on the project's
repository.

Anything you do contribute is licensed `MIT OR Apache-2.0`, like the rest of
the project, as the README says.
