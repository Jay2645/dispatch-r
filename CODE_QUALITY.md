# Code quality

What good code looks like in Dispatch-R. The automatic checks enforce what
they can (`docs/process/checks.md` lists them); the rest is for the author
and the reviewer. When a check and clean code disagree, clean code wins and the
check changes.

## Write for people

Code is written to be read, understood, and changed by a person, with no AI
agent's help. Small functions with plain names, a structure that follows the
problem, no clever tricks, no generated bulk, and no copy-and-paste where a
shared piece would do. If a person would struggle to maintain it, it is not
done, however well it works or however many checks it passes.

**Tools are built for humans.** Someone who is running this project should
have the bare minimum amount of setup to get started and get coding. Tools
intended for use only by AI agents are the special case, as the LLMs
themselves can handle getting set up and verifying their functionality.
Remember that humans must be able to work fully in this repository without
the assistance of an AI agent.

**Words stay plain.** Text a person reads (on a screen, in the translation
files, or in a document) is not rewritten to be more precise or to answer a
reviewer in advance. Text leaves out any qualifier, hedge, or caveat that a
reader does not need, and anything already implied or said in the same place.
Change wording when it is wrong, when a typical reader would be led to believe
something false or do the wrong thing, or when it breaks a stated rule. Wording
already committed, or that the owner's own words call accepted, is not reworded
to answer a review or to be more precise; it changes when it is wrong,
misleading in that sense, or breaks a stated rule, or when the owner or the work
in hand calls for it.

**The happy path runs down the left margin.** In a function, each bad
condition is checked first and leaves early (return, `?`, `continue`); the
work that follows stays at the outermost level, and the last statement is
the success case. Keep nesting shallow: no `else` after a branch that
returns, and no pyramid of conditions. A multi-line `if`, `match`, `for`,
`while`, or `loop` has a blank line before and after, unless the block opens
or closes the block around it or ends with a comma, as a match arm does
(`scripts/check-blank-lines.py`).

**We follow the [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/)
2.2 AA standard where possible.** This applies down to our source code,
meaning that every source file should be easy and clear to understand
(this does not imply it is heavily commented), well-structured, and
organized for human readability and navigation. Things should be
logically grouped together and obvious navigation aids should be
provided to help people move through and understand the flow of the code.

### A11Y Project checklist

The A11Y Project's checklist applies to everything: what we build, mockups, our
documentation, and even our source code. It is in
[docs/process/accessibility-checklist.md](docs/process/accessibility-checklist.md).

## Shape

- **Small and plain.** A function does one thing and fits on a screen; a
  name says what the thing is or does. Limits are in `clippy.toml` and
  `ruff.toml`.
- **The standard path first.** Where a mainstream tool, library, or the platform
  already does the job, use it instead of building our own, and prefer the
  established project to a thin wrapper around it. Anything we build ourselves
  comes with a sentence or two that names the tools we compared and says what
  this project needs that they lack. Put that in the module's opening comment or
  the README beside the module, so a later reader can check it again, and make
  no claim about all other projects, such as `no published crate does this`.
- **One way to do a thing.** Errors, logging, configuration, and naming are
  handled the way the rest of the project handles them. Before writing a
  helper, look for the one that exists. Don't write a new way to search if
  we already have a search helper; don't add a new way of making a button
  if we already have a button library. There is always one way of doing
  things in mockups and the final result.
- **No abstraction that earns nothing:** no trait with one implementation,
  no layer that only passes calls along, no option nobody asked for, no
  branch for a case that cannot happen.
- **Errors are reported, not hidden.** A failure is returned to the caller,
  not swallowed, logged in its place, or turned into something that looks
  like success.
- **Nothing is repeated automatically if repeating it could do harm.** A
  command that moves a train or writes to a decoder is never retried unless
  repeating it is known to be harmless.
- **Shared state changes in one step,** never read, change, and write back
  where another request could step in between.
- **One setting per behavior.** Before adding a setting, option, or
  environment variable, look for one that already controls something
  similar, and extend it. A new one is named in the change description with
  the reason it cannot share an existing one.
- **No fallbacks to old behavior of our own.** Until the first release there
  is nothing of ours to stay compatible with: when behavior changes, the old
  path goes. Matching [JMRI](https://www.jmri.org/)'s files is a requirement,
  not a fallback, and once a release is out, files people saved with it stay
  readable.
- **Delete what you replace.** No dead code, no commented-out code, and no
  second copy.
- **Fix the cause where it starts,** not each place it shows up. No sleep or
  timeout added to paper over a race, and no warning silenced instead of
  fixed.
- **No setting without a real second value, and no unexplained numbers:**
  inline the one, give the other a name that says what it is.
- **Check every unfamiliar call** against the documentation for the exact
  version the project pins, before using it.

## Tests

- **A test checks behavior.** It says what the code should do, and it would
  fail if the code stopped doing it. An assertion like "the result exists"
  proves nothing, and a test that repeats the code's own steps proves only
  that the code is the code.
- **Every bug fix comes with a test that fails without the fix,** wherever a
  test can be written. A screen problem gets its check in
  `tools/screen-check`.
- **Coverage is a map, never a target.** There is no percentage to reach,
  because a number invites tests that run code without checking it. For the
  module you change, list the behaviors that matter, see which no test
  checks, and test those.
- **Mutation testing keeps tests honest.** On a pull request, every change
  the mutation tool makes to the changed code must make some test fail, or
  the reviewer is told why it need not.
- **A test that would pass whatever the code did is removed.** A mock that
  stands in for the very code under test is removed.
- **Tests are not weakened to make a change pass.** If a test is wrong, fix
  it as a change of its own, with the reason.
- **Protocol code is tested with real messages:** captured from hardware, or
  the examples a published specification gives. Code that reads messages from
  outside is also fuzzed: fed random and malformed input, it must never
  panic or hang.
- **Expected results come from outside the code.** Whoever writes a feature
  does not also invent what its tests expect: the expected values come from
  the requirements, a specification, a captured message, or tests written
  first by someone else. Otherwise the code and its tests can share the same
  mistake.
- **Red first, and show it.** A new test is run before the fix or feature
  exists, and its failure is part of the evidence for the change.
- **Check what a person would notice.** An assertion checks the state that
  changed (the record saved, the train stopped, the file written), not only
  that a call returned "OK".
- **The running program is tested from outside too.** End-to-end tests start
  their own copy of the server, confirm it is the copy they started, and
  drive it through the same interface people and tools use, checking what
  changed. They are written from the requirements and the interface's
  published description, by someone who has not read the code behind it,
  so they test what Dispatch-R promises rather than what it happens to do.

## Comments

For any comment, ask whether a competent [Rust](https://www.rust-lang.org/)
programmer with no model railroad or JMRI background would be surprised by
this line. If so, say why it is the way it is. If not, say nothing.

- **Say why, not what.** The code already says what it does. A comment earns
  its place by giving a reason, a limit, a trap, or the unit and range of a
  number.
- **Explain what looks arbitrary.** Much of this code matches the behavior of
  something else: a protocol, a decoder, JMRI. Where a line is odd because the
  outside world is odd, say so. Name the source: the section of the
  specification, or what JMRI was seen to do. These are the comments most
  worth writing.
- **Every public item gets a doc comment** (`///`): one sentence on what it is
  for, in the caller's terms. Add what errors it returns, and an example where
  the use is not obvious. A `///` doc comment runs at most three lines of
  text outside its Errors, Panics, and Safety sections, not counting example
  code. Every crate, and every Rust module in it, opens with a short
  paragraph (`//!`) saying what it is for.
- **A private item gets a comment only if it passes the test above.**
- **Keep it short.** If an explanation runs past a dozen lines, it belongs in
  the crate's README or a decision record, with a pointer to it from the code.
- **Write sentences a person would say** in comments and in the text of messages
  and errors. Keep a subject next to its verb ("The settings file is not valid",
  not "The settings file, in its folder under the profile, is not valid"). Never
  end the words before a colon with a preposition ("JMRI keeps its files in two
  folders: a user-files folder and a roster folder", not "The two folders a JMRI
  profile keeps its files in: ..."). Put an example at the end instead of
  between a noun and what describes it. Write "either A or B", not "A, or B".
  Say a possessive once ("its files and roster", not `its files and its
  roster`). Name a thing in full ("the per-computer setting", not "a computer's
  own" or "the shared one", and "and an optional per-computer file", not "and,
  optionally, ..."). Say what a program does instead of what it knows or wants.
  Use "as determined from", not ", worked out from". State a rule plainly, not
  as "Do not X: ...". State a fact instead of pointing to one of the project's
  documents in brackets. State a choice without defending it: no story of a
  search, and no `deliberately` or `by design`. Make no claim that can go out of
  date, such as `no published crate does this`. State each rule in its own words
  instead of pointing back at something said earlier (`the same goes for`,
  `such a thing`, `and so does`, `likewise`). Point to a document with "See X for
  Y". [Vale](https://vale.sh/) refuses each of these shapes in Rust (rules in
  `.vale/DispatchR`). In Markdown and in the comments of Python, shell, YAML, and
  TOML files, Vale refuses the repeated possessive, the defending words, the
  claims that go out of date, the sentences that point back, and the documents
  that say how.
- **A test's name says what it proves.** Comment a test only to say where its
  expected values came from, such as a captured message.
- **Use a serial comma** before the last item of a list of three or more, as
  in "trains, cars, and track". Vale refuses a list without one in Rust,
  in Markdown, and in the comments of Python, shell, YAML, and TOML files.
- **Write ID in prose,** and a name from the code (`id`) in backticks.
- **Wrap comments at column 80,** counting the indentation, as rustfmt's
  `comment_width` does. Break a line only where the next word would not fit.
  Code blocks, tables, link definitions, and indented lines, other than a
  list item's, are kept as written.
- **Leave these out:**
  - a comment that repeats the name or the code in other words;
  - a running commentary of steps ("first we...", "now we...");
  - what the code used to do, who changed it, or why it was changed. The
    commit message is the place for that;
  - banners and dividers;
  - code that has been commented out. Delete it;
  - anything copied from JMRI's comments.
- **A comment that is wrong is worse than none.** When you change code, fix or
  delete the comments beside it in the same change.

**About as many comments as comparable crates.** Doc comments are what the
rules above require, and no more. Comments other than doc comments are
counted as lines per line of non-test code; the middle half of comparable
open-source crates falls between 0.02 and 0.08 in a library crate
(stand-alone, the core, or a module's shared part), 0.02 and 0.06 in a server
part, and 0.01 and 0.04 in a screens part. Aim for about the middle. All
comments together run around 0.3 in published library crates, and library
crates aim for that too. Never add a comment only to reach a number. A crate
of 1,000 code lines or more fails the checks when its comment lines per code
line pass 1.0 in all in a library, or 0.8 in a server or screens part, or
when its comments other than doc comments pass 0.18 in a library, 0.14 in a
server part or 0.09 in a screens part. The counter cannot tell comments in a
test module written inside an ordinary file from the code's own, but leaves
out a file of tests only, so captured-message tests with notes on their
bytes go in a test file of their own. The count never fails a crate for too
few. Which crates are compared, and how, is in
`scripts/comment-density/README.md`.

What is checked for you: a public item with no doc comment, a public function
that can fail with no "Errors" section, a broken link between doc comments (the
compiler, [clippy](https://github.com/rust-lang/rust-clippy), and `cargo doc`),
and banners, running commentary, change stories, commented-out code, empty
to-dos, over-long comments, over-long doc comments, "id" written in prose (prose
says ID; the name in the code goes in backticks), and one-line doc comments that
only repeat the name below them (`scripts/check-comments.sh`, which reads the
`//` comments in Rust, and looks for emoji and decorative symbols in
[Python](https://www.python.org/) and JavaScript comments too), and a crate of
1,000 code lines or more with far more comments than comparable published and
open-source crates of its kind (`scripts/check-comment-density.py`, which never
fails a crate for too few), and a comment line that is too wide or broken early
(`scripts/check-comment-wrap.py`). Whether a comment says anything useful, and
whether it is still true, is for the reviewer.
