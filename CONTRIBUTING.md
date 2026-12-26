# Contributing to Dispatch-R

This file is for anyone who works on Dispatch-R, whether a person or an AI
coding agent. It assumes nothing but this repository. Every rule is written out
here. Nothing depends on a tool or a note you do not have.

## Files and folders

| | |
|---|---|
| [README.md](README.md) | What the project is |
| [docs/VISION.md](docs/VISION.md) | The project's direction, in plain words |
| [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) | The requirements. Each requirement has an ID, and every change is measured against the requirements. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The build order and the status of each piece |
| [docs/architecture/](docs/architecture/README.md) | Decision records on the design and the reasons for it |
| [docs/process/review.md](docs/process/review.md) | How a change is reviewed before it is committed |
| [AI_POLICY.md](AI_POLICY.md) | How LLMs may be used here |
| [AGENTS.md](AGENTS.md) | Extra instructions for LLM coding agents |
| [docs/reference/](docs/reference/README.md) | Descriptions of what [JMRI](https://www.jmri.org/) and the protocols do. If our code has to behave the same way, we write that code from these descriptions. |
| `crates/` | The code. One folder per crate. |

Consider the [guiding principles](docs/VISION.md#guiding-principles) first in
every decision.

Read the vision and the requirements before designing anything a user will
see, and the decision records before changing how the pieces fit together.

## Who decides what

The project has goals of its own. They are set by its **owner**: whoever
maintains the repository your change is finally meant for. "The owner", with
nothing after it, always means that person in this file and in the requirements.
The owner of a railroad or a layout is always written out that way.

If you are working in your own copy and mean to send your work back, you are
free to try anything there. But a change sent back is measured against the
project's requirements as they stand, even where you would have liked them
to be different. If you think the goals themselves should change, raise that
with the owner first; do not edit the requirements as part of your change.

## Getting set up

You need a recent stable [Rust](https://www.rust-lang.org/), installed with
[rustup](https://rustup.rs/). The file `rust-toolchain.toml` picks the
toolchain and the extra components by itself.

```sh
cargo build --workspace
cargo test --workspace
```

## AI/LLM policy

The project allows LLMs to be used, in a responsible way.
See [AI_POLICY.md](AI_POLICY.md) for what that means, and for how LLM agents
send their work in.

## The rules

How the code itself should read, be tested, and be commented is in
[CODE_QUALITY.md](CODE_QUALITY.md). The rules below cover safety,
licenses, and the contents of a commit.

### Protected code

Protected code is the emergency stop's path from button to command
station, the code allowed to use `unsafe` (see below), and the checks that
decide who may do what. The files are listed in
[docs/process/protected-files.txt](docs/process/protected-files.txt). A change
to protected code is made only for a task that names it. The tests cover the
case that must be refused as well as the case that must work. The emergency
stop, the sign-in checks, the permission checks, and either exception to the
no-unsafe rule get the closest reading of all in review.

### Safe Rust

- No `unsafe` in any code we control, and none in any interface we provide.
  The workspace forbids it and the automatic checks look for it.
- Try every safe alternative first: a different crate, a different design, a
  small cost in speed. If none of them works, stop and ask the owner. Never
  add it on your own.
- A dependency may use `unsafe` inside itself. Given a choice of two, prefer the
  safer one.
- Loading plugins and running user scripts are the two exceptions, because a
  user has to switch each one on. If either ever needs `unsafe`, that code
  goes in a small crate of its own and nowhere else. The steps are in
  `docs/process/checks.md`.
- No panics in library code: no `unwrap()`, `expect()`, `panic!`,
  `unreachable!`, `todo!`, `unimplemented!`, or unchecked indexing outside
  tests. Return an error. [Clippy](https://github.com/rust-lang/rust-clippy)
  warns about each of these. [ast-grep](https://ast-grep.github.io/) refuses an
  `assert!` in library code. An arithmetic overflow is for the reviewer to catch.

### Licenses

- The project is licensed `MIT OR Apache-2.0`. Anyone may use, change, and share
  Dispatch-R, even commercially.
- Nothing that we add may take those rights away. Anyone must still be able to
  share a working copy of Dispatch-R, even a changed one.
- A crate needs a permissive license, such as MIT, Apache-2.0, BSD, ISC, Zlib,
  Unicode, Unlicense, or CC0. If we do not change a crate, MPL-2.0 is fine for
  it too. `deny.toml` has the full list. If a crate offers a choice of licenses,
  one license from the list is enough. Ask the owner before you add a license to
  the list.
- If a library is already on the computer, Dispatch-R may use it even under the
  LGPL or a proprietary license. [WebKitGTK](https://webkitgtk.org/) on Linux
  and [WebView2](https://learn.microsoft.com/microsoft-edge/webview2/) on
  Windows are examples. We do not put a copy of such a library in our packages.
  If a package uses an LGPL library, the package names the library and includes
  the text of the LGPL.
- Never link to a library under the GPL or the AGPL, even if the library is
  already on the computer. The whole program would then fall under that license.
  Dispatch-R may still exchange data with a separate program under any license,
  such as JMRI.
- Fonts shipped with Dispatch-R may also be under the
  [SIL Open Font License](https://openfontlicense.org/) 1.1, used unmodified.
- Tools used only while developing, never shipped or linked into
  Dispatch-R (the screen check's [Node](https://nodejs.org/) packages, for example),
  may carry any open-source license.
- A new dependency needs a reason in the change's description, and a look
  at the crate itself: that it exists under that exact name (not a
  look-alike), is maintained, and is widely used.

### JMRI: match it, never copy it

JMRI's code is GPL version 2 (with a linking exception, which does not
apply to us because we never link JMRI), and its website and documentation
are CC BY-SA 4.0. We copy neither of them: descriptions of how JMRI behaves
are written in our own words.

JMRI's maintainers have said that its decoder definitions and signal system
definitions may be converted into formats made for Dispatch-R and shipped under
this project's license, with credit. Every file whose content comes from JMRI
starts with a short comment, in the form that file uses for comments, saying
that the original content comes from JMRI (jmri.org), and the documentation
credits JMRI® next to the licensing information. JMRI's XML schemas may be
used to check files we write in JMRI's formats.

- Dispatch-R reads and writes JMRI's files, speaks its protocols, and
  matches its behavior where that helps users. File formats, protocols,
  algorithms, and behavior can be matched freely.
- Never translate code line by line from JMRI,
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

  It helps if one person does the first step and another the second. If one
  person does both, they do them at different times. Either way, the code is
  never written with JMRI's source open beside it.
- JMRI's original files, such as its decoder definitions, are never copied
  into this repository. Definitions converted from them follow the credit
  rule above.
- **Work with JMRI.** Before deciding how to save something, look at how JMRI
  will read it, and save it the way that makes the most sense to JMRI.
- For the first step, [docs/reference/README.md](docs/reference/README.md)
  has the command that clones JMRI and a list of the folders that matter most.

### Real layouts and real data

- Tests and examples use a simulated command station. Never send a command to
  a real layout unless its owner has asked you to.
- Never write to a layout folder that someone uses. Work on a copy
  until its owner says otherwise. Reading it is fine.
- Never lose work. Before deleting, overwriting, or moving anything, make sure
  it is committed or backed up, and know how to undo the step. A script or
  command that changes files or settings offers a dry run (`--dry-run`) that
  shows what it would do, and the dry run goes first. Check that a change
  did what it should before calling it done.
- Backups go outside the repository, in the folder beside it named after it
  with "-backups" on the end, so they can never be committed. Each backup is a
  new folder of its own whose name gives the date and what it protects. If an LLM
  agent commits in your copy of the repository, a commit hook deletes backups that
  are more than 14 days old. A backup may hold a file that git has never tracked.
  Keep another copy of that file somewhere else.

### Lean on what already exists

- Before you write a crate, look for one. If a published crate already does
  most of the job, and its license and upkeep are acceptable, use it. A crate
  that does 70% or more of the job is enough. Put whatever it lacks in a small
  helper crate on top. An exception is if a crate has a known security flaw that
  would make it dangerous to use (temporary mitigations away from such insecure
  crates are okay), or if it leans heavily on `unsafe` for little gain compared
  to writing something ourselves.
- If a published crate needs a newer Rust than your crate's `rust-version`,
  raise `rust-version` when you add the published crate. A newer Rust is never a
  reason to turn a crate down.
- If an existing program does a whole feature's job better than we would and has
  a workable interface, connect to it instead of building the feature. Leave
  visual automation to [Node-RED](https://nodered.org/), and leave photos to a
  photo library.

### Crates

- Every crate lives in `crates/<name>/`, takes its shared settings from the
  workspace (`*.workspace = true`), and sets `[lints] workspace = true`.
- Every crate sets its own `rust-version`. Set it to the oldest Rust that
  all the crate's dependencies support.
- A crate that is specific to Dispatch-R is named `dispatchrr-<something>`.
- A protocol or a file format gets a stand-alone crate of its own, which does
  not depend on Dispatch-R and does no I/O, so that anyone can reuse it. It has
  a plain name with no prefix; check that the name is free before you use it. A
  name never uses another project's trademark as if it were our own brand. Only
  the two crates made for JMRI, `jmri-records` and `dispatchrr-jmri-storage`,
  have JMRI in their names, and their READMEs say that the JMRI project did not
  make them. Every other crate, module, file, and screen has a name without
  [DecoderPro](https://www.jmri.org/help/en/html/apps/DecoderPro/index.shtml) or
  JMRI. Saying what something works with ("reads and writes JMRI folders") is
  fine.
- Anything specific to one manufacturer stays in crates of its own. Nothing
  outside that manufacturer's crates depends on them. The one exception is the
  program's list of crates to include. If you take that manufacturer's
  crates off the list, the program still builds and runs.
- How the crates fit together is set out in
  [the architecture outline](docs/architecture/0001-architecture-outline.md).

### Words a user reads

- Write them in plain, railroader-friendly American English.
- Never write them into the code. Every word a person reads goes in the
  translation files, so the program can be translated.
- See [decision record 0002](docs/architecture/0002-translation.md) for where
  the translation files go and how their keys are named.
- The `Display` and `Debug` text of a type in a library crate is for
  developers and logs, and stays in English in the code. What a user is shown
  comes from the translation files.

### Write for someone who has only this repository

- **No private references.** Nothing you commit may depend on, or refer to
  the contents of, anything that is not in the repository: a plan, a phase
  number, a step number, a work-package ID, a handoff note, a private file.
  This rule covers code, comments, documents, and commit messages.
  (Saying that `*.local.md` files exist, as this file does, is fine.)
- **Mark unfinished work with `TODO`,** so that a search finds it. Give the goal
  and the reason for it, as in "TODO: read the roster. The roster is needed
  before a locomotive can be picked from a list." The reader has not seen your
  plan, so leave its stages out.
- **Link other projects.** The first time a document names another project, it
  links to that project's website or its [GitHub](https://github.com/)
  repository, or both. Comments in scripts and settings files have no links, so
  write the address after the name: `Vale (https://vale.sh/)`.
- **No personal details.** No names of people and no e-mail or network
  addresses. No host names or file paths from someone's computer, and nothing
  about anyone's home, club, or collection. Use made-up examples.
- Whoever runs a copy of this project keeps their own details and working
  notes in files named `*.local.md`, and in the working folders listed in
  `.gitignore`. Those are never committed.
- **Everything is written for someone who does not have access to an LLM.**
  Writing for people is the primary way of writing things in this repository,
  not an afterthought. LLMs are the special case, and by default everything is
  focused on humans and is human-centric. LLM-specific instructions go in
  LLM-specific files, and stay out of the way of humans. The default
  configuration is for humans, and LLMs do special configuration for their
  setup.

### Say what the project does

- Write down what Dispatch-R does and how. Leave out things it does not do
  and ideas that were once considered and dropped.
- The one exception: if a reader would expect something and be left wondering
  why it is missing, say so in a sentence, with the reason. A JMRI feature
  that Dispatch-R leaves out is the usual case.
- **One current answer.** When something changes, edit the text that states
  it, in every document that states it, so that no two passages disagree.
  Git history keeps the old text, so delete it rather than leave it beside a
  note that it was replaced.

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
    - **Robust**: Digital content should be compatible with many browsers,
      devices, and assistive technology, and stay accessible even as
      technology evolves
- As this applies down to our source code, it means that every source file
  should be easy and clear to understand (this does not mean it is heavily
  commented), well-structured, and organized.
- The output of that source code must also be easy and clear to understand,
  well-structured, and organized.
- The
  [A11Y Project provides a checklist that should be followed.](https://www.a11yproject.com/checklist/)

## Steps for every change

1. **Try every screen you change on a phone-sized screen, a desktop one, and the
   tablet and narrow-window sizes between them** (at least 320, 360, 390, 412,
   600, 768, 1024, 1280, and 1920 pixels wide). The device toolbar in a browser
   is enough to set these sizes. Try each one in both looks and in both light
   and dark. Each time, open every menu, list, picker, and dialog on the screen,
   and try every hover and selected state. Make all these checks in each of the
   three major browser engines: [Chromium](https://www.chromium.org/),
   [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko)
   ([Firefox](https://www.firefox.com/)), and [WebKit](https://webkit.org/)
   (Safari). Nothing may be cut off, scroll sideways, sit on top of something
   else, or be hard to read, at any of those sizes. `tools/screen-check` runs
   these checks, and more, on a page for you. Run it once for each engine.
   Screens use only web features that are Baseline "widely available" (ACC-12);
   [MDN](https://developer.mozilla.org/) shows each feature's Baseline status.
   When a person finds a screen problem the checker missed, the fix includes a
   new check, or a sharper one, that would have caught it.
2. **Add tests with new logic.** Code for a protocol needs tests built from
   real messages: ones captured from the hardware, or the examples a published
   specification gives. Every bug fixed comes with a test that fails
   without the fix; a screen problem gets its check in `tools/screen-check`.
   See `CODE_QUALITY.md` for what makes a test worth having.
3. **Let the checks run.** The checks in `docs/process/checks.md` run by
   themselves on every pull request. You run the screen check in step 1
   yourself. If you keep a private word list, also run
   `python3 scripts/check-private-terms.py`.
4. **Get it reviewed.** The review is done by someone who did not do the work
   and has not been told what to expect. The steps of a review and the
   list of problems to look for are in
   [docs/process/review.md](docs/process/review.md). Documents
   are reviewed in the same way as code.
   - Work done directly in the project's repository is reviewed before it
     is committed.
   - A change sent in from outside is reviewed as a pull request by the
     owner. The owner reviews and merges every pull request, with one exception.
     If every commit in a pull request is from
     [Dependabot](https://docs.github.com/code-security/dependabot), an agent
     that works for the owner may review and merge it.
   - If nobody else can review it, the decision belongs to whoever owns the
     repository you are committing to, which is either the project's repository
     or your fork of it. If that is not you, do not commit it, and say so
     where they will see it.
5. **Commit** with an imperative summary line and a short body saying why.
   Keep each change small and about one thing, in a commit of its own that a
   person can read and understand without the other commits. One pull request
   may hold several small fixes. A pull request changes at most 400 lines of
   the program. Only the owner can let a bigger one through. Changes to Rust,
   HTML, CSS, JavaScript, and `Cargo.toml` files count toward the limit.
   Documents, translation files, tests, and developer scripts have no limit.
   Generated files have no
   limit either. To mark a file as generated, give it the `linguist-generated`
   attribute in `.gitattributes`. A change much larger than its purpose needs is
   a warning sign, and is split or trimmed before it goes in. Everyone who has
   their name
   on the commit answers for that code. Just because an LLM authored a
   commit does not mean that the human who prompted the LLM is excused from
   knowing what the commit does; the human must be able to fully explain each
   commit and the reasoning behind it, in detail. Each change must leave the
   code better than before, not merely no worse. "Done" means the thing was
   run and used the way a person would use it, not only that the checks pass.
6. **Publishing is in the owner's hands.** Do not push to the project's
   repositories unless the owner has asked you to. Before anything is
   published, the commits about to go out are checked the same way as the
   files, messages included: no personal details and no private references.
   (`git log -p` over the unpublished commits shows them.) Whoever pushes the
   main branch does it as a fast-forward and never forces a push. After each
   merge, whoever merged pushes the same main branch, unchanged, to the
   project's mirror on [Tangled](https://tangled.org/). If the automatic checks
   then fail on what was pushed, fix it with a new commit.

When the project's direction changes,
[docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) and
[docs/VISION.md](docs/VISION.md) are updated in the same change. A design
decision that affects how the pieces fit together gets a decision record.
Reversing an accepted record is the owner's call: say so and ask.

## If GitHub is down

If only the automatic checks are down, stay on [GitHub](https://github.com/) and
run the checks yourself. The change is merged once the checks on GitHub have
passed.

If you cannot push to GitHub or open a pull request there, use the project's copy
on [Tangled](https://tangled.org/). The README has its address.

1. Run the commands at the top of [checks.md](docs/process/checks.md) on your own
   machine. If you ran the commit hooks in a clone before the outage, use that
   clone. The first time the hooks run in a clone, they download files from
   GitHub. That download fails while GitHub is down.
2. Push your branch to Tangled. If you are not allowed to push to the project,
   push the branch to a fork on Tangled instead. Then open a pull request on
   Tangled from that branch. Leave Tangled's main branch as it is.
3. The review takes place on Tangled. To show new commits to the reviewer, push
   them to the same branch, then choose "Resubmit" on the pull request.
4. Push the same branch to GitHub and open a pull request there when GitHub is
   back. In its description, add a link to the pull request on Tangled. The owner
   can then read the review that took place there. The owner merges the pull
   request on GitHub after the checks pass.

If the outage lasts a long time, the owner may merge on Tangled instead. When
GitHub is back, push Tangled's main branch to a new branch on GitHub. Then open
one pull request from that branch into GitHub's main branch. The owner merges
that pull request with "Create a merge commit". A squash or a rebase would give
the commits new hashes, and the two main branches would no longer match. If the
pull request is over the size limit, the owner adds the "large change" label.

## Sending a change from outside

Changes from outside are welcome. Please open an issue before you write
anything large, then send your change as a pull request on the project's
repository.

Anything you do contribute is licensed `MIT OR Apache-2.0`, like the rest of
the project.
