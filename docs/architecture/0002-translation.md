# 0002. Translation

**Status:** Accepted

## The decision

Every word Dispatch-R shows a person comes from text files in the format of
[Project Fluent](https://projectfluent.org/), read by the
[`fluent-bundle`](https://github.com/projectfluent/fluent-rs) crate. The files
live beside the code of the crate that uses them, are built into the program,
and are plain text that a translator can edit without knowing
[Rust](https://www.rust-lang.org/). In the Realistic look, railroad terms change
to the words of the railroad's region and era. A make-believe language, produced
from the English text, shows up any words that were written into the code by
mistake.

This record settles the tool and the layout of the text files, which the
architecture outline ([0001](0001-architecture-outline.md), "Translation, from
the first screen") left open.

## Why Fluent

The outline asks for plurals and word order that differ between languages, and
for whole sentences with marked gaps. The outline also calls for one
formatting step for numbers and dates. Language and region must be separate
settings, and the automatic checks need a make-believe language. Fluent, which
Mozilla designed and translates [Firefox](https://www.firefox.com/) with, covers
each of these.

- **A sentence is one message,** with named gaps (`{ $code }`) and the choices
  a language needs (plural forms, grammatical gender) written inside the
  message by the translator, not in our code. English needs two forms, "1 item"
  and "3 items". A language with four plural forms writes four.
- **Terms.** A message can refer to a term (`{ -box }`). Changing the term in
  one place changes every message that uses it. A region, an era, or a scale can
  then rename railroad things without rewriting every sentence (below). The
  sentences of a language choose their articles and endings by the attributes of
  a term, such as its grammatical gender, so swapping a term keeps the grammar
  right.
- **The crates are the reference implementation.** `fluent-bundle` and
  `fluent-pseudo` come from the Project Fluent organization and are licensed
  `Apache-2.0 OR MIT`. They are pure Rust and are used widely. They build for
  the browser (`wasm32-unknown-unknown`). They also build with the oldest Rust
  that `dispatchrr-core` supports. Using them follows the rule to lean on what already
  exists.
- **What they bring in passes the license check.** Their dependencies come
  from several authors, and each has a license on the list in `deny.toml`.
  One of them, `self_cell`, offers `Apache-2.0` as one choice beside a GPL
  one, and the project takes it under `Apache-2.0`. `self_cell` also uses
  `unsafe` inside itself, which the project's rule allows for a dependency.
- **Translators have tools for it.** Fluent files are plain text, and
  [Pontoon](https://github.com/mozilla/pontoon), the platform Mozilla
  translates with, is built around them.
- **It does not tie us to a screen framework.** The screens get their words
  from the text lookup, the part of Dispatch-R that wraps `fluent-bundle`
  directly, so a change of screen framework leaves every text file and every
  call as it is.

The alternative most people would expect is
[GNU gettext](https://www.gnu.org/software/gettext/). Its messages are keyed
by the English sentence, and its plural support covers numbers only, with no
equivalent of Fluent's terms, which the region setting relies on.

## Design

### Messages and keys

- Every message has a key made of lowercase words joined by hyphens, and the
  first word is the area of the message, as in `inventory-next-code` and
  `shop-bad-order-title`.
- The other words in a key describe the message. For example,
  `shop-bad-order-title` is the title of the shop's list of bad order cars. Do
  not build the key from the English wording. When someone rewords the English,
  the key stays the same.
- Arguments are named for what they hold: `{ $code }`, `{ $count }`,
  `{ $place }`.
- A message that a translator could misread gets a comment (`#`) in the file
  saying where it is shown and what fills each gap.

### Where the files are

Each crate that shows words keeps its own messages. Railroad terms are kept
in crates that both the server and the screens can depend on, never in a
shell, because the shells have nothing in them about railroads:

```
crates/dispatchrr-railroad-terms/
  i18n/
    en-US/
      terms.ftl                            the shared railroad terms, in ordinary words
      region-north-america.ftl             what North American practice calls them
      region-north-america-1950s.ftl       words that were different in the 1950s
      scale-n.ftl                          what N scale modelers call them
crates/dispatchrr-inventory-screens/
  i18n/
    en-US/
      dispatchrr-inventory-screens.ftl     this crate's messages
crates/dispatchrr-equipment/
  i18n/
    en-US/
      matching-words.ftl                   words to look for in typed names
crates/dispatchrr-web-shell/
  i18n/
    en-US/
      dispatchrr-web-shell.ftl             words every screen uses (Yes, Cancel, the jobs)
```

- One folder per language, named by its language tag (`en-US`, `de`,
  `en-GB`). American English is the source language.
- A crate's messages file is named after the crate and holds messages only.
  Every key starts with its area, so two crates' keys never collide.
- **`dispatchrr-railroad-terms` defines the terms many modules share** (box, bad
  order, yard, switch list), once per language. A term's entry holds that
  language's ordinary word and any attributes its grammar needs. The crate holds
  only text files, so a server part and a screens part can both list it.
- **A module adds terms of its own** in its shared part, in a `terms.ftl`
  beside its messages, with names that start with its area (`-inventory-...`)
  so that they cannot collide with anyone else's. A module from outside the
  project does the same, without touching any other crate.
- A region file is named `region-<region>.ftl`. It sits beside the `terms.ftl`
  whose terms it renames. A region file holds only the terms that the region has
  a different word for. When Dispatch-R loads a region file, the terms in it
  replace the same terms in `terms.ftl`. Every term in a region file must also
  be in `terms.ftl`.
- Era files are named `region-<region>-<era>.ftl`, because the words of an era
  depend on the region. An era file follows the same rules as a region file. It
  holds only the terms that differ from the region file. The region file for
  North America has the words of the 1990s.
- If a module or a plugin adds a region or an era, these files stay in its own
  crate instead.
- Scale files are named `scale-<scale>.ftl` and follow the same rules: they
  sit beside the `terms.ftl` whose terms they rename, hold only the terms that
  scale's modelers call something else, with the attributes their grammar
  needs, and never add a term.

### Loading the files

- The program, which is a list of modules, gathers the files of every crate
  it includes. For each language, the program puts those files together into one
  set of messages. Every module shares that set. Fluent calls such a set a
  bundle.
- The Realistic look uses a second set: the same files, with the railroad's
  region files loaded over the `terms.ftl` files, and its era files loaded over
  those. The Friendly look uses the first set and so always reads in everyday
  words.
- A scale's words are everyday words to the people who use that scale, so they
  apply in both looks. Each set has a variant for each scale that has a file. In
  that variant, the scale file is loaded last, over all the others. Text about
  one item comes from the variant for the item's scale. For example, a heading
  is not tied to one item. Such text comes from the variant for the layout's
  scale.

### Language, region, and era

- **Language belongs to the person or the device** (0001). People choose a
  language in their personal menu. Until they choose a language, they see the
  first language on their phone's list that Dispatch-R has. A close match counts,
  such as `de` for a phone set to `de-AT`. If Dispatch-R has none of the
  languages, they see the layout's default language (UI-37).
- **A language ships only when it is complete.** An automatic check fails if a
  language is missing a message, so a new English message needs a translation in
  every shipped language before it is merged. The check uses the count of
  missing messages from
  [compare-locales](https://github.com/mozilla/compare-locales), which Mozilla
  made for Firefox. It skips the region, era, and scale files, because they hold
  only the words that differ. `l10n.toml` lists the languages. American English
  and British English are the first two.
- **A missing message is never shown in English.** A plugin can still be missing
  a message when the program runs. Every build then shows the message as
  gibberish, so that people notice the gap. `fluent-pseudo` makes the gibberish
  from any language that has the message. The lookup puts brackets around the
  gibberish. `fluent-pseudo` can change only Latin letters, so Russian text
  would look normal without the brackets. A message counts as missing if it uses
  a term that its language does not define.
- **Safety labels stay readable.** Each control that stops trains or cuts track
  power shows a symbol beside its word. The words for stopping, cutting power,
  and clearing a stop come from Dispatch-R, even in a plugin, so every shipped
  language has them. If someone adds another language, Dispatch-R offers that
  language only if it has these words.
- **Region and era belong to the railroad** (UI-21). A shared place or screen
  follows the region and era chosen for it (UI-15). Region and era change the
  words of the Realistic look only. In that look, the region and era files for
  the language replace the terms they define. A sentence such as
  "Write { -label-code } on the label" then takes the railroad's word without a
  second copy of the sentence.
- **The Friendly look uses the railroad words that the reader knows. The
  Realistic look uses the words of the railroad on the layout.** A turnout is
  called "points" in Britain. A British guest at an American layout sees "points"
  in the Friendly look and "turnout" in the Realistic look. The American words
  come from the British English region file for North America.
- If a language has no file for the era, people see the region's words. If it
  has no file for the region either, they see the ordinary terms.
- **A scale can have words of its own** (UI-9), such as N scale's "jewel case"
  for a box. A scale's words apply in both looks. If a scale and a region have
  different words for the same item, people see the scale's word. The scale's
  word also replaces the era's word.
- The first region and era are North American practice in the 1990s, in American
  English. A new region or era needs one file for each language that has
  different words for it. Adding the words needs no change to the code.

### How messages address people

- Some languages change words to match a person's gender. "Êtes-vous sûr ?" asks
  a man if he is sure, and "Êtes-vous sûre ?" asks a woman.
- **Translators choose words that fit anyone,** such as "Confirmer ?". A native
  speaker checks that these words sound natural.
- **Messages about someone else use the person's name,** as in "Sam took the
  train". Every language keeps these messages neutral, even if its past tense
  changes with a person's gender. The English messages use "they" if a sentence
  needs a pronoun.
- TODO: Add a personal setting, "How should Dispatch-R address you?", before the
  first language ships where neutral words would sometimes sound unnatural.
  Follow these rules:
  - Only languages that need the setting show it. The first choice is neutral,
    and nobody has to change it.
  - Dispatch-R never guesses the answer from a name, and never shows the answer
    to anyone else.
  - The translator writes all three forms inside the message, like the plural
    forms. The text lookup fills in `$form-of-address`:

    ```
    account-signed-in = { $form-of-address ->
        [feminine] Vous êtes connectée.
        [masculine] Vous êtes connecté.
       *[neutral] Bienvenue.
    }
    ```

  - An automatic check fails if one of the three forms is missing.
    compare-locales counts such a message as complete.

### Words to look for in typed names

- Some rules look for words in names that people typed. For example, a
  [JMRI](https://www.jmri.org/) location called "Shelf 2" is probably storage
  ([0005](0005-inventory.md)). Each language has its own lists of these words.
- A crate keeps its lists in `matching-words.ftl`. Each list is one message. Each
  line of the message holds one word or phrase, in lowercase:

  ```
  # Words in the name of a place that stores equipment. Include plurals.
  equipment-storage-words =
      shelf
      shelves
      carry case
  ```

- A translator lists the words that modelers use in names, including words
  borrowed from English. The list can be longer or shorter than the English one.
- The lists come from the layout's default language (UI-37). People with
  different languages on their screens then get the same suggestions.
- Every shipped language has every list. If a plugin has no list in the layout's
  language, the rules that need the list suggest nothing. The American English
  list would miss a German shelf called "Regal" and suggest the wrong role for
  it.
- TODO: Decide how to find a word that is joined to another word. The rules
  compare whole words, so "regal" does not match "Wandregal" (wall shelf).
  German, Dutch, and the Scandinavian languages join words, and Japanese has no
  spaces. Settle this before any of these languages ships.

### Built in

- The text files are compiled into the program, so the web page carries its
  words with it and needs no internet, as at a show. Every language adds to the
  size of the page a phone loads. If the download stays under 1 MB, the page
  includes every language.
- A test in each crate loads all its files and fails on a file that does not
  parse, and on a message in another language that uses a gap the English
  message does not have. The test allows `$form-of-address` in every message.
  (Leaving a gap out is allowed: some languages need to.)
- A test over the whole program loads each language's assembled set, in both
  looks, and fails on a message that refers to a term the set does not define,
  and on a region, era, or scale file that defines a term its `terms.ftl` lacks.
- To show a message, the code for a screen calls `message("web-shell-home")`
  with the key of the message in quotes. If the message has gaps, the code calls
  `message_with` with the same key and a value for each gap. An automatic check
  looks up each key in the American English files. If a key is not there, the
  check fails.

### The make-believe language

- `fluent-pseudo`, from the same organization, turns the American English
  text into an accented, lengthened imitation of it ("Ŧħee ƞeeẋŧ ŀȧȧƀeeŀ ƈooḓee").
  The imitation has no files of its own, because `fluent-pseudo` is applied to
  the English set as it is shown. Development builds offer the imitation as one
  more language.
- If a screen in this imitation still shows plain English, someone wrote those
  words into the code instead of the translation files. The lengthening also
  shows where a screen assumes how long a word is.
- Every crate with screens has a test that draws each screen in the make-believe
  language. If any plain English is left on a screen, the test fails. The test
  runs without a browser. Dispatch-R puts the make-believe text in square
  brackets. A screen also shows data, such as the name of a car. The test puts
  square brackets around each name that it makes up, as in `[ATSF 2650]`. If a
  word is outside the brackets, someone wrote that word into the code.
- Screens are also checked in three shapes of text, because a screen that
  fits English can still fail elsewhere: the longest, the shortest (Japanese
  or Chinese, where a label of two characters must still look like a
  control), and the tallest (Thai, whose marks above and below the line must
  not be cut off). Until those translations exist, the screen checker makes
  stand-ins of each shape.
- How much longer a translation runs depends on how long the text is. A label
  under about 10 characters can grow to two or three times its English
  length. The growth falls as text gets longer, to about 30% for long running
  text. English text is written to leave that much room, and the checker's
  stand-in for the longest text grows by the same scale.
- When a word fits English but not another language, the layout is fixed
  first, so the space grows or wraps for every language. Only if that cannot
  work does that one language choose a shorter word. The others stay as
  they are.

### Numbers, dates, and units

- Each type of value goes through one formatting step, which follows the
  language. No screen formats a value by itself.
- The text lookup formats numbers, lengths, speeds, and the date and time of the
  fast clock. It also formats real dates that are not on the web page, such as
  the date on a printed switch list.
  `fluent-bundle` does not format numbers by language itself. The crate offers
  a hook for this (`set_formatter`), and the lookup uses it. The
  [`icu_decimal`](https://crates.io/crates/icu_decimal) crate writes each
  number. An English reader sees `12,345`, and a German reader sees `12.345`.
- On the web page, the browser formats real dates and times of day. A screen gets
  the text from the function `date_and_time` of the web shell. The browser
  already has the date formats of each language, and it uses the time zone of the
  person's device.
- Fluent's `NUMBER()` function is used inside messages only to choose plural
  and ordinal forms. The lookup turns Fluent's built-in functions on.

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

- The `Display` and `Debug` text of a library type is for developers and logs.
  That text stays in English in the code. See `CONTRIBUTING.md`.
- Names that Dispatch-R gives things outside itself (in Home Assistant, on
  printed paperwork) are words a person reads, so they come from the files too.

## What follows

- The text lookup is part of the core ("text lookup" in the outline). It takes
  the text it is given and does no file or network access itself. The crates
  embed their files and hand them over.
- If a crate shows words, it uses the text lookup in the core. The crate never
  depends on `fluent-bundle` directly. This way, the text lookup stays the one
  place that uses Fluent.
