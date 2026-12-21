# 0002. Translation

**Status:** Accepted

## The decision

Every word Dispatch-R shows a person comes from text files in the format of
[Project Fluent](https://projectfluent.org/), read by the [`fluent-bundle`](https://github.com/projectfluent/fluent-rs)
crate. The files live beside the code of the crate that uses them, are built
into the program, and are plain text that a translator can edit without
knowing [Rust](https://www.rust-lang.org/). In the Realistic look, the
railroad's region swaps in its own
words for railroad terms on top of the person's language. A make-believe language, produced from the
English text, shows up any words that were written into the code by mistake.

This fills in what the architecture outline
([0001](0001-architecture-outline.md), "Translation, from the first screen")
left to this record, which settles the tool and the layout of the text files.

## Why Fluent

The outline asks for plurals and word order that differ between languages, and
for whole sentences with marked gaps. The outline also wants a single formatting
step for numbers and dates. Language and region must be separate settings, and
the automatic checks need a make-believe language. Fluent, which Mozilla
designed and translates [Firefox](https://www.firefox.com/) with, covers each of
these.

- **A sentence is one message,** with named gaps (`{ $code }`) and the choices
  a language needs (plural forms, grammatical gender) written inside the
  message by the translator, not in our code. English can say "1 item" and
  "3 items"; a language with four plural forms writes four.
- **Terms.** A message can refer to a term (`{ -box }`). Changing the term in
  one place changes every message that uses it. That is how a region or a
  scale renames railroad things without rewriting every sentence (below). A
  term can carry attributes, such as its grammatical gender, that a language's
  sentences choose their articles and endings by, so swapping a term keeps the
  grammar right.
- **The crates are the reference implementation.** `fluent-bundle` and
  `fluent-pseudo` come from the Project Fluent organization and are licensed
  `Apache-2.0 OR MIT`. They are pure Rust, build for the browser
  (`wasm32-unknown-unknown`) and on the oldest Rust this workspace supports,
  and are used widely. Using them follows the rule to lean on what already
  exists.
- **What they bring in passes the license check.** Their dependencies come
  from several authors, and each has a license on the list in `deny.toml`;
  one of them, `self_cell`, offers `Apache-2.0` as one choice beside a GPL
  one, and the project takes it under `Apache-2.0`. `self_cell` also uses
  `unsafe` inside itself, which the project's rule allows for a dependency.
- **Translators have tools for it.** Fluent files are plain text, and
  Mozilla's own translation platform,
  [Pontoon](https://github.com/mozilla/pontoon), is built around them.
- **It does not tie us to a screen framework.** Dispatch-R's own text lookup
  wraps `fluent-bundle` directly. The screens call that lookup, so a change of
  screen framework leaves every text file and every call as it is.

The alternative most people would expect is
[GNU gettext](https://www.gnu.org/software/gettext/). Its messages are keyed
by the English sentence, and its plural support covers numbers only, with no
equivalent of Fluent's terms, which the region setting relies on.

## How it works

### Messages and keys

- Every message has a key made of lowercase words joined by hyphens, starting
  with the area it belongs to: `inventory-next-code`, `shop-bad-order-title`.
- A key names what the message is for, never its English wording, so that
  rewording the English does not change the key.
- Arguments are named for what they hold: `{ $code }`, `{ $count }`,
  `{ $place }`.
- A message that a translator could misread gets a comment (`#`) in the file
  saying where it appears and what fills each gap.

### Where the files are

Each crate that shows words keeps its own messages. Railroad terms are kept
in crates that both the server and the screens can depend on, never in a
shell, because the shells know nothing about railroads:

```
crates/dispatchrr-railroad-terms/
  i18n/
    en-US/
      terms.ftl                            the shared railroad terms, in ordinary words
      region-north-america.ftl             what North American practice calls them
      scale-n.ftl                          what N scale modelers call them
crates/dispatchrr-inventory-screens/
  i18n/
    en-US/
      dispatchrr-inventory-screens.ftl     this crate's messages
crates/dispatchrr-web-shell/
  i18n/
    en-US/
      dispatchrr-web-shell.ftl             words every screen uses (Yes, Cancel, the jobs)
```

- One folder per language, named by its language tag (`en-US`, `de`,
  `en-GB`). American English is the source language and is always complete.
- A crate's messages file is named after the crate and holds messages only.
  Every key starts with its area, so two crates' keys never collide.
- **`dispatchrr-railroad-terms` defines the terms many modules share** (box, bad
  order, yard, switch list), once per language. A term's entry holds that
  language's ordinary word and any attributes its grammar needs. It is a small
  shared crate of text files and nothing else, so a server part and a screens
  part can both list it.
- **A module adds terms of its own** in its shared part, in a `terms.ftl`
  beside its messages, with names that start with its area (`-inventory-...`)
  so that they cannot collide with anyone else's. A module from outside the
  project does the same, without touching any other crate.
- Region files are named `region-<region>.ftl`, sit beside the `terms.ftl`
  whose terms they rename, and hold only the terms the region calls something
  other than the language's ordinary word. They override; they never add a
  term that `terms.ftl` lacks.
- Scale files are named `scale-<scale>.ftl` and follow the same rules: they
  sit beside the `terms.ftl` whose terms they rename, hold only the terms that
  scale's modelers call something else, with the attributes their grammar
  needs, and never add a term.

### How the files are put together

- The program, which is a list of modules, gathers the files of every crate
  it includes. For each language that makes one set of messages (in Fluent's
  words, a bundle) shared by every module.
- The Realistic look uses a second set: the same files, with the railroad's
  region files loaded over the `terms.ftl` files. The Friendly look uses the
  first set and so always reads in everyday words.
- A scale's words are everyday words to the people who use that scale, so
  they apply in both looks. Each set has a variant for each scale that has a
  file: the scale file is loaded last, over `terms.ftl` and over any region
  file. Text about one item comes from the variant for the item's scale; text
  not tied to one item, such as a heading, from the layout's scale.

### Language and region

- **Language belongs to the person or the device,** as the outline says. The
  lookup tries the person's language first and falls back to American English
  for any message not yet translated, so a half-finished translation still
  shows a complete screen. A message that refers to a term its language does
  not define yet counts as not translated, and is shown in English too.
- **Region belongs to the railroad,** as era does (UI-21), and a shared
  place or screen follows the region chosen for it (UI-15). Region shapes
  the Realistic look only (UI-7). In that look, the region file for the language replaces
  the terms it defines. A sentence such as "Write { -label-code } on
  the label" then takes the region's word without a second copy of the
  sentence.
- A region with no file in the person's language shows that language's
  ordinary terms.
- **A scale can have words of its own** (UI-9), such as N scale's "jewel
  case" for a box. Unlike a region, a scale's words apply in both looks, and
  win over the region's for the terms they define (above).
- North American practice, in American English, is the only region built at
  first. Adding one means adding one region file for each language that has
  words of its own for it; no code changes for the words.

### Built in

- The text files are compiled into the program, so the web page carries its
  words with it and needs no internet, as at a show. Every language adds to
  the size of the page a phone loads; whether the page loads only the
  person's language is settled with the experiment that measures the page on
  a phone.
- A test in each crate loads every one of its files and fails on a file that
  does not parse, and on a message in another language that uses a gap the
  English message does not have. (Leaving a gap out is allowed: some
  languages need to.)
- A test over the whole program loads each language's assembled set, in both
  looks, and fails on a message that refers to a term the set does not define,
  and on a region or scale file that defines a term its `terms.ftl` lacks. A
  second test fails on a key used in the code that the American English file
  lacks; that needs the screens to name their keys in one recognizable way,
  which is settled with the first screen.

### The make-believe language

- `fluent-pseudo`, from the same organization, turns the American English
  text into an accented, lengthened imitation of it ("Ŧħee ƞeeẋŧ ŀȧȧƀeeŀ ƈooḓee").
  The imitation has no files of its own, because `fluent-pseudo` is applied to
  the English set as it is shown. Development builds offer the imitation as one
  more language.
- Any plain English on a screen shown in it was written into the code instead
  of coming from the files. The lengthening also shows where a screen assumes
  how long a word is.
- The automatic checks render the screens in the make-believe language and
  fail on any plain English words left on them. How that is done is set with
  the first screen, because it depends on how screens are tested.
- Screens are also checked in three shapes of text, because a screen that
  fits English can still fail elsewhere: the longest, the shortest (Japanese
  or Chinese, where a label of two characters must still look like a
  control), and the tallest (Thai, whose marks above and below the line must
  not be cut off). Until those translations exist, the screen checker makes
  stand-ins of each shape.
- How much longer a translation runs depends on how long the text is. A label
  under about 10 characters can grow to two or three times its English
  length; the growth falls as text gets longer, to about 30% for long running
  text. English text is written to leave that much room, and the checker's
  stand-in for the longest text grows by the same scale.
- When a word fits English but not another language, the layout is fixed
  first, so the space grows or wraps for every language. Only if that cannot
  work does that one language choose a shorter word; the others stay as
  they are.

### Numbers, dates, and units

- Numbers, dates, times, the fast clock, lengths, and speeds go through one
  formatting step in Dispatch-R's text lookup, which follows the language.
  `fluent-bundle` does not format numbers by language itself; it offers a
  hook for this (`set_formatter`), and the lookup uses it. Which crate does
  the formatting is chosen with the first screen that shows a number to a
  person.
- Fluent's `NUMBER()` function is used inside messages only to choose plural
  and ordinal forms; the lookup turns Fluent's built-in functions on.

### Invisible marks around gaps

- Fluent puts an invisible mark on each side of whatever fills a gap, so that
  a name in a right-to-left script cannot scramble the sentence around it.
  The screens keep those marks.
- Text that leaves Dispatch-R or is meant to be copied is produced with the
  marks turned off: names given to things in
  [Home Assistant](https://www.home-assistant.io/), printed paperwork,
  printed labels, and anything a person may copy and type back in, such as a
  label code. A copied label code must match the one typed (INV-6).
- Wherever a code or a name is typed or pasted in, those two marks are
  removed before it is matched, so text copied from a screen still finds what
  it names.

### Text that is not for a person

- The `Display` and `Debug` text of a library type is for developers and logs,
  and stays in English in the code, as `CONTRIBUTING.md` says.
- Names that Dispatch-R gives things outside itself (in Home Assistant, on
  printed paperwork) are words a person reads, so they come from the files too.

## What follows

- The text lookup is part of the core ("text lookup" in the outline). It takes
  the text it is given and does no file or network access itself; the crates
  embed their files and hand them over.
- Each crate that shows words lists `fluent-bundle` through the core, never
  directly, so the lookup stays the one place that knows about Fluent.
