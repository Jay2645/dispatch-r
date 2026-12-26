# Code quality

What good code looks like in Dispatch-R. The automatic checks enforce what
they can (`docs/process/checks.md` lists them); the rest is for the author
and the reviewer. If a check refuses clean code, change the check and keep the
code as it is.

**A false report from a check is a bug in the check.** If a check reports good
work, fix the check. Then add a test that fails without the fix. If the check
comes from another project, change its settings, and write the reason beside the
setting. Never ask a person or an LLM to judge which reports to ignore. That
judgment can be wrong. If a check often gives false reports, people and LLMs
learn to overlook the real problems too. If a wording rule reports a sentence,
reword the sentence. Only the project's owner decides that a wording rule is
wrong.

## Write for people

Code is written to be read, understood, and changed by a person, with no AI
agent's help. Functions are small and have plain names, and the structure
follows the problem. If several places need the same code, write it once and
share it. Leave out clever tricks and large amounts of generated code. If a
person would struggle to maintain the code, it is not done, however well it
works or however many checks it passes.

**Tools are built for humans.** Someone who is running this project should
have the bare minimum amount of setup to get started and get coding. Tools
intended for use only by AI agents are the special case, as the LLMs
themselves can handle getting set up and verifying their functionality.
Humans must be able to work fully in this repository without the help of
an AI agent.

**Words stay plain.** People read our text on screens, in the translation files,
and in documents. If the only reason to rewrite that text is to make it more
precise, leave the text alone. Do not guess what a reviewer might object to. If
a reviewer does object, you can change the text then. Leave out any qualifier or
hedge that a reader does not need. Say each thing once. If a nearby sentence
already makes the point, do not make the point again. Change wording when it is
wrong, when a typical reader would be led to believe something false or do the
wrong thing, or when it breaks a stated rule. If the text is already committed,
leave it alone. If the owner has accepted the text, leave it alone too. Do not
change that text just because a reviewer objects to it. Do not change it just to
make it more precise. You can still change the text if it is wrong, misleads a
typical reader, or breaks a stated rule. You can also change it if the owner
asks, or if the work you are doing needs the change.

**The happy path runs down the left margin.** In a function, each bad
condition is checked first and leaves early (return, `?`, `continue`); the
work that follows stays at the outermost level, and the last statement is
the success case. Keep nesting shallow, with no `else` after a branch that
returns and no pyramid of conditions. A multi-line `if`, `match`, `for`,
`while`, or `loop` has a blank line before and after it. The first statement in
a block needs no blank line before it. The last statement in a block needs no
blank line after it. A match arm that ends with a comma needs no blank lines
around it. `scripts/check-blank-lines.py` checks these blank lines.

**We follow the [WCAG](https://www.w3.org/WAI/standards-guidelines/wcag/)
2.2 AA standard where possible.** The standard also applies to our source code.
Every source file should be easy and clear to understand
(this does not imply it is heavily commented), well-structured, and
organized for human readability and navigation. Things should be
logically grouped together and obvious navigation aids should be
provided to help people move through and understand the flow of the code.

### A11Y Project checklist

The A11Y Project's checklist applies to everything: what we build, mockups, our
documentation, and even our source code. The checklist is in
[docs/process/accessibility-checklist.md](docs/process/accessibility-checklist.md).

## Shape

- **Small and plain.** A function does one thing and fits on a screen.
  Choose names that make the purpose of each thing clear. Limits are in
  `clippy.toml`, `ruff.toml`, and
  `tools/screen-check/lint/eslint.config.mjs`.
- **The standard path first.** If a mainstream tool, library, or the platform
  already does the job, use it instead of building our own, and prefer the
  established project to a thin wrapper around it. When you build something
  yourself, explain in a sentence or two why this project needs it. List the
  tools you compared, and explain why they do not work for this project. Put the
  explanation in the module's opening comment or in the README beside the
  module. Months later, a reader can check whether the explanation is still
  true. You cannot check every project, so do not write sentences such as `no
  published crate does this`.
- **One way to do a thing.** Errors, logging, configuration, and naming are
  handled the way the rest of the project handles them. Before writing a
  helper, check whether we already have one. Don't write a new way to search if
  we already have a search helper; don't add a new way of making a button
  if we already have a button library. Follow this rule in mockups and in the
  finished program.
- **Use `snake_case` for the names of fields and values in our own data
  formats** (for example, `after_road_number`). Our data formats are the
  settings files, the saved files, and the JSON that the server sends and
  receives. If a standard or another program sets a name, keep that spelling.
  HTTP header names are one example. The `omrif` crate keeps the names of the
  [OMRIF](https://www.omrif.com/) format. Message names in the translation files
  use hyphens, which is the usual style for
  [Fluent](https://projectfluent.org/) files.
- **Every abstraction earns its place.** Leave out a trait with one
  implementation, a layer that only passes calls along, an option nobody
  asked for, and a branch for a case that cannot happen.
- **Every error is reported.** A failure is returned to the caller, and is
  never swallowed, logged in place of being returned, or turned into
  something that looks like success.
- **Nothing is repeated automatically if repeating it could do harm.** A
  command that moves a train or writes to a decoder is never retried unless
  repeating it is known to be harmless.
- **Shared state changes in one step.** Do not read a value, change it, and
  write it back in separate steps. Another request could change the value
  before the last step.
- **One setting per behavior.** Before adding a setting, option, or
  environment variable, look for one that already controls something
  similar, and extend it. A new one is named in the change description with
  the reason it cannot share an existing one.
- **No fallbacks to old behavior of our own.** Until the first release,
  nobody depends on how Dispatch-R behaved before. When you change a behavior,
  delete the code for the old behavior. Matching
  [JMRI](https://www.jmri.org/)'s files is a requirement, so the code for that
  stays. Once a release is out, files people saved with it stay readable.
- **Delete what you replace,** along with dead code, commented-out code,
  and second copies.
- **Fix the cause where it starts,** not each place it shows up. If two tasks
  race, fix the race. A sleep or a timeout only hides it. Fix a warning instead
  of silencing it.
- **No pointless settings, and no unexplained numbers.**
  If a setting would always have the same value, leave the setting out. If a
  reader would wonder where a number comes from, give the number a name that
  explains it.
- **Check every unfamiliar call** against the documentation for the exact
  version the project pins, before using it.

## Tests

- **A test checks behavior.** A test describes what the code should do, and
  fails when the code does something else. An assertion like "the result exists"
  proves nothing. If a test repeats the steps of the code, a mistake in the code
  is also in the test, and the test still passes.
- **Every bug fix comes with a test that fails without the fix,** wherever a
  test can be written. A screen problem gets its check in
  `tools/screen-check`.
- **Use coverage to find code that no test runs.** The project sets no
  percentage to reach. A percentage would lead people to write tests that run
  code without checking what it does. For the module you change, list the
  behaviors that matter, see which no test checks, and test those.
- **Mutation testing shows whether the tests catch mistakes.** On a pull
  request, the mutation tool edits the code that you changed. For every edit the
  tool makes, at least one test must fail. Sometimes an edit makes no
  difference to what the program does, and no test can catch it. If you find an
  edit like that, add it to `.cargo/mutants.toml`, and write the reason beside it.
  The tool then skips that edit.
- **A test that would pass whatever the code did is removed.** A mock that
  stands in for the code under test is removed.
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
- **Run a new test before the fix or feature exists.** At that point, the test
  has to fail. Show the failure when you send the change. The failure shows that
  the test can catch the problem.
- **Check what a person would notice.** An assertion checks the state that
  changed (the record saved, the train stopped, the file written), not only
  that a call returned "OK".
- **The running program is tested from outside too.** End-to-end tests start
  their own copy of the server, confirm it is the copy they started, and
  drive it through the same interface people and tools use, checking what
  changed. The person who writes these tests works from the requirements and the
  interface's published description. That person must not have read the code
  behind the interface. The tests then check what Dispatch-R promises to do.

## Comments

For any comment, ask whether a competent [Rust](https://www.rust-lang.org/)
programmer with no model railroad or JMRI background would be surprised by
this line. If so, say why it is the way it is. If not, say nothing.

- **Say why, not what.** Anyone can read the code to see what it does. A comment
  should give a reason or a limit, warn about an easy mistake, or give the unit
  and range of a number.
- **Explain what looks arbitrary.** Much of this code matches the behavior of
  something else: a protocol, a decoder, JMRI. If a line is odd because the
  outside world is odd, say so. Name the source, such as a section of the
  specification or a file that JMRI saved. These are the comments most worth
  writing.
- **Every public item gets a doc comment** (`///`): one sentence describing what
  the item does, in the caller's terms. Add what errors it returns, and an
  example where the use is not obvious. A `///` doc comment runs at most three
  lines of text. You can go past three lines for example code, a `TODO:`
  paragraph, or an Errors, Panics, or Safety section. Every crate, and every
  Rust module in it, opens with a short paragraph (`//!`) describing what that
  crate or module does.
- **A private item gets a comment only if it passes the test above.**
- **Keep it short.** If an explanation runs past a dozen lines, it belongs in
  the crate's README or a decision record, with a pointer to it from the code.
- **Write sentences a person would say** in comments and in the text of messages
  and errors. Keep a subject next to its verb, name a thing in full, state a
  fact without defending it, and make no claim that can go out of date. Point to
  a document with "See X for Y". If an LLM agent wrote a comment or a message,
  the commit hooks use [Vale](https://vale.sh/) to refuse many of the sentences
  that break these rules. A few of the rules check a person's writing too. See
  `.vale/DispatchR` for the wording rules of this project. When a sentence is
  refused, the message explains how to rewrite the sentence.
- **Make each sentence true by itself.** If a later sentence takes back
  part of an earlier one, a person has to read both to know what happens. Do not
  write `If every item has a label, the screen hides the button. But if the
  button is on, or if a person has clicked it, the screen still shows it.` Write
  `The screen shows the button in three cases: an item has no label, the button is
  on, or a person has clicked the button.`
- **Name a test after the behavior it proves.** Comment a test only to say where its
  expected values came from, such as a captured message.
- **Use a serial comma** before the last item of a list of three or more, as
  in "trains, cars, and track".
- **Write whole sentences.** Do not cut a sentence in two and open the second half
  with "Or". Write `JMRI may be saving the file, or someone may have reset
  Operations.` Do not write `JMRI may be saving the file. Or someone may have reset
  Operations.`
- **Start a comment about unfinished work with `TODO`,** and say what is missing
  and why it matters.
- **Write ID in prose,** and a name from the code (`id`) in backticks.
- **Wrap comments at column 80,** counting the indentation. Break a line only
  where the next word would not fit.
- **Leave these out:**
  - a comment that only rephrases the name or the code;
  - a running commentary of steps ("first we...", "now we...");
  - what the code used to do, who changed it, or why it was changed. The
    commit message is the place for that;
  - banners and dividers;
  - code that has been commented out. Delete it;
  - anything copied from JMRI's comments.
- **A comment that is wrong is worse than none.** When you change code, fix or
  delete the comments beside it in the same change.

**About as many comments as comparable crates.** Write only the doc comments
that the rules above require. Never add a comment only to reach a number. A
large crate with far more comments than comparable crates fails the checks. The
figures to aim for are in `scripts/comment-density/README.md`.
