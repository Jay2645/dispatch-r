# Code quality

What good code looks like in Dispatch-R. The automatic checks enforce what
they can (`CONTRIBUTING.md` lists them); the rest is for the author and the
reviewer. When a check and clean code disagree, clean code wins and the
check changes.

## Write for people

Code is written to be read, understood and changed by a person, with no AI
agent's help. Small functions with plain names, a structure that follows the
problem, no clever tricks, no generated bulk, and no copy-and-paste where a
shared piece would do. If a person would struggle to maintain it, it is not
done, however well it works or however many checks it passes.

**Words stay plain.** Text a person reads (on a screen, in the translation
files or in a document) is not rewritten to be more precise or to answer a
reviewer in advance: no qualifiers, hedges or caveats added only to be safe,
and nothing spelled out that is already implied or said in the same place.
Change wording when it is wrong, when a typical reader would be led to
believe something false or do the wrong thing, or when it breaks a stated
rule. Wording already committed, or that the owner's own words call
accepted, is not reworded to answer a review or to be more precise; it
changes when it is wrong, misleading in that sense or breaks a stated rule,
or when the owner or the work in hand calls for it.

**The happy path runs down the left margin.** In a function, each bad
condition is checked first and leaves early (return, `?`, `continue`); the
work that follows stays at the outermost level, and the last statement is
the success case. Keep nesting shallow: no `else` after a branch that
returns, and no pyramid of conditions.

## Shape

- **Small and plain.** A function does one thing and fits on a screen; a
  name says what the thing is or does. Limits are in `clippy.toml` and
  `ruff.toml`.
- **The standard path first.** Where a mainstream tool, library or the
  platform already does the job, use it instead of building our own, and
  prefer the established project to a thin wrapper around it. Anything we
  do build ourselves comes with its argument: the alternatives looked at,
  and why ours is better. The argument goes in the module's opening comment
  or the README beside it, so it can be checked again later.
- **One way to do a thing.** Errors, logging, configuration and naming are
  handled the way the rest of the project handles them. Before writing a
  helper, look for the one that exists.
- **No abstraction that earns nothing:** no trait with one implementation,
  no layer that only passes calls along, no option nobody asked for, no
  branch for a case that cannot happen.
- **Errors are reported, not hidden.** A failure is returned to the caller,
  not swallowed, logged in its place, or turned into something that looks
  like success.
- **Nothing is repeated automatically if repeating it could do harm.** A
  command that moves a train or writes to a decoder is never retried unless
  repeating it is known to be harmless.
- **Shared state changes in one step,** never read, change and write back
  where another request could step in between.
- **One setting per behavior.** Before adding a setting, option or
  environment variable, look for one that already controls something
  similar, and extend it. A new one is named in the change description with
  the reason it cannot share an existing one.
- **No fallbacks to old behavior of our own.** Until the first release there
  is nothing of ours to stay compatible with: when behavior changes, the old
  path goes. Matching [JMRI](https://www.jmri.org/)'s files is a requirement,
  not a fallback, and once a release is out, files people saved with it stay
  readable.
- **Delete what you replace.** No dead code, no commented-out code, no
  second copy kept "just in case".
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
- **A test that would pass whatever the code did is removed.** So is a mock
  standing in for the very code under test.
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

The test for any comment: would a competent [Rust](https://www.rust-lang.org/)
programmer who knows nothing about model railroads or JMRI be surprised by
this line? If so, say why it is the way it is. If not, say nothing.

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
(the compiler, [clippy](https://github.com/rust-lang/rust-clippy) and
`cargo doc`), and banners, running commentary, change stories, commented-out
code, empty to-dos and over-long comments (`scripts/check-comments.sh`, which
reads the `//` comments in Rust, and looks for emoji and decorative symbols in
[Python](https://www.python.org/) and JavaScript comments too). Whether a
comment says anything useful, and whether it is still true, is for the
reviewer.
