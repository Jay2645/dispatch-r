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

This is a checklist reproduced from the
[A11Y Project website.](https://www.a11yproject.com/checklist/) You can
also get it in JSON form from their
[GitHub](https://github.com/a11yproject/a11yproject.com/blob/db739f2bdb7cbfcde2f63a6a205b5a3c697c5434/src/_data/checklists.json),
where it is licensed under the Apache 2.0 license.

This checklist applies to everything: what we build, mockups, our
documentation, and even our source code. The checklist focuses on web
development and uses many web development terms/references; when things do
not translate 1:1 we always choose or create the closest equivalent
functionality. For example, we likely will not have an autocomplete that
works in phone numbers, but we will have results that search and filter
through rolling stock - that is something that should have autocomplete
applied to it. Autocomplete there predicts and filters ahead of time what the user
sees, while still allowing for a new input.

#### Content

- Use plain language and avoid figures of speech, idioms, and
  complicated metaphors.
  [Write content at an 8th grade reading level.](https://datayze.com/readability-analyzer.php)
- Make sure that `button`, `a`, and `label` element content is unique and
  descriptive. Terms like "click here" and "read more" do not provide any
  context. Some people navigate using a list of all buttons or links on a
  page or view. When using this mode, the terms indicate what will happen if
  navigated to or activated.
- Use left-aligned text for left-to-right (LTR) languages, and right-aligned
  text for right-to-left (RTL) languages. Centered-aligned or justified text
  is difficult to read.

#### Global code

<!-- vale DispatchR.SerialComma = NO -->
- Validate your HTML. [Valid HTML](https://validator.w3.org/nu/) helps to
  provide a consistent, expected experience across all browsers and assistive
  technology.
  <!-- vale DispatchR.SerialComma = YES -->
- Use a `lang` attribute on the `html` element. This helps assistive
  technology such as screen readers to pronounce content correctly.
- Provide a unique `title` for each page or view. The `title` element,
  contained in the document's `head` element, is often the first piece of
  information announced by assistive technology. This helps tell people what
  page or view they are going to start navigating.
- Ensure that viewport zoom is not disabled. Some people need to increase
  the size of text to a point where they can read it. Do not stop them from
  doing this, even for web apps with a native app-like experience. Even
  native apps should respect Operating System settings for resizing text.
- Use landmark elements to indicate important content regions.
  [Landmark regions](https://www.w3.org/TR/wai-aria-practices/examples/landmarks/HTML5.html)
  help communicate the layout and important areas of a page or view, and can
  allow quick access to these regions. For example, use the `nav` element to
  wrap a site's navigation, and the `main` element to contain the primary
  content of a page.
- Ensure a linear content flow. Remove `tabindex` attribute values that
  aren't either 0 or -1. Elements that are inherently focusable, such as
  links or button elements, do not require a tabindex. Elements that are not
  inherently focusable should not have a tabindex applied to them outside of
  very specific use cases.
- Avoid using the `autofocus` attribute. People who are blind or who have low
  vision may be disoriented when focus is moved without their permission.
  Additionally, autofocus can be problematic for people with motor control
  disabilities, as it may create extra work for them to navigate out from
  the autofocused area and to other locations on the page/view.
- Allow extending session timeouts. If you cannot remove session timeouts
  altogether, then let the person using your site easily turn off, adjust, or
  extend their session well before it ends.
- Remove `title` attribute tooltips. The `title` attribute has numerous
  issues, and should not be used if the information provided is important for
  all people to access. An acceptable use for the `title` attribute would be
  labeling an `iframe` element to indicate what content it contains.

#### Keyboard

- Make sure there is a visible focus style for interactive elements that are
  navigated to via keyboard input. Can a person navigating with a keyboard,
  [switch](https://axesslab.com/switches/), voice control, or screen reader
  see where they currently are on the page?
- Check to see that keyboard focus order matches the visual layout. Can a
  person navigating with a keyboard or screen reader move around the page in
  a predictable way?
- Remove invisible focusable elements. Remove the ability to focus on
  elements that are not presently meant to be discoverable. This includes
  things like inactive drop down menus, off screen navigations, or modals.

#### Images

- Make sure that all `img` elements have an `alt` attribute. `alt` attributes
  (alt text) give a description of an image for people who may not be able to
  view them. When an `alt` attribute isn't present on an image, a screen
  reader may announce the image's file name and path instead. This fails to
  communicate the image’s content.
- Make sure that decorative images use null `alt` (empty) attribute values.
  Null `alt` attributes are also sometimes known as empty `alt` attributes.
  They are made by including no information between the opening and closing
  quotes of an `alt` attribute. Decorative images do not communicate
  information that is required to understand the website's overall meaning.
  Historically they were used for flourishes and
  [spacer gif](https://en.wikipedia.org/wiki/Spacer_GIF) images, but tend
  to be less relevant for modern websites and web apps.
  <!-- vale DispatchR.SerialComma = NO -->
- Provide a text alternative for complex images such as charts, graphs, and
  maps. Is there a plain text which lists points on the map or sections of a
  flowchart? Describe all visible information. This includes graph axes,
  data points and labels, and the overall point the graphic is communicating.
  <!-- vale DispatchR.SerialComma = YES -->
- For images containing text, make sure the alt description includes the
  image's text. For example, the FedEx logo should have an alt value of
  "FedEx."

#### Headings

- Use heading elements to introduce content. Heading elements construct a
  document outline, and should not be used for purely visual design.
- Use only one `h1` element per page or view. The `h1` element should be used
  to communicate the high-level purpose of the page or view. Do not use the
  `h1` element for a heading that does not change between pages or views (for
  example, the site's name).
- Heading elements should be written in a logical sequence. The order of
  heading elements should descend, based on the "depth" of the content. For
  example, a `h4` element should not appear on a page before the first `h3`
  element declaration. A tool such as
  [headingsMap](https://www.a11yproject.com/resources/#headingsmap) can help
  you evaluate this.
- Don't skip heading levels. For example, don't jump from a `h2` to a `h4`,
  skipping a `h3` element. If heading levels are being skipped for a
  specific visual treatment, use CSS classes instead.

#### Lists

- Use list elements (`ol`, `ul`, and `dl` elements) for list content. This
  may include sections of related content, items visually displayed in a
  grid-like layout, or sibling `a` elements.

#### Controls

- Use the `a` element for links. Links should always have a `href` attribute,
  even when used in Single Page Applications (SPAs). Without a `href`
  attribute, the link will not be properly exposed to assistive technology.
  An example of this would be a link that uses an `onclick` event, in place
  of a `href` attribute.
- Ensure that links are recognizable as links. Color alone is not sufficient
  to indicate the presence of a link. Underlines are a popular and commonly-
  understood way to communicate the presence of link content.
- Ensure that controls have `:focus` states. Visible focus styles help people
  determine which interactive element has keyboard focus. This lets them know
  that they can perform actions like activating a button or navigating to a
  link's destination.
- Use the `button` element for buttons. Buttons are used to submit data or
  perform an on-screen action which does not shift keyboard focus. You can
  add `type="button"` to a `button` element to prevent the browser from
  attempting to submit form information when activated.
- Provide a skip link and make sure that it is visible when focused. A
  [skip link](https://www.a11yproject.com/posts/skip-nav-links/) can be used
  to provide quick access to the main content of a page or view. This allows
  a person to easily bypass globally repeated content such as a website's
  primary navigation, or persistent search widget.
- Identify links that open in a new tab or window. Ideally, avoid links that
  open in a new tab or window. If a link does, ensure the link's behavior
  will be communicated in a way that is apparent to all users. Doing this
  will help people understand what will happen before activating the link.
  While this technique is technically not required for compliance, it is an
  often-cited area of frustration for many different kinds of assistive
  technology users.

#### Tables

- Use the `table` element to describe tabular data. Do you need to display
  data in rows and columns? Use the `table` element.
- Use the `th` element for table headers (with appropriate `scope`
  attributes). Depending on how complex your table is, you may also consider
  using `scope="col"` for column headers, and `scope="row"` for row headers.
  Many different kinds of assistive technology still use the scope attribute
  to help them understand and describe the structure of a table.
- Use the `caption` element to provide a title for the table. The table's
  `caption` should describe what kind of information the table contains.

#### Forms

- All inputs in a form are associated with a corresponding `label` element.
  Use a `for`/`id` pairing to guarantee the highest level of browser/
  assistive technology support.
- Use `fieldset` and `legend` elements where appropriate. Does your form
  contain multiple sections of related inputs? Use fieldset to group them,
  and legend to provide a label for what this section is for.
- Inputs use `autocomplete` where appropriate.
  [Providing a mechanism](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#autofill)
  to help people more quickly, easily, and accurately fill in form fields
  that ask for common information (for example, name, address, phone
  number).
- Make sure that form input errors are displayed in list above the form
  after submission. This provides a way for assistive technology users to
  quickly have a high-level understanding of what issues are present in the
  form. This is especially important for larger forms with many inputs. Make
  sure that each reported error also has a link to the corresponding field
  with invalid input.
- Associate input error messaging with the input it corresponds to.
  Techniques such as
  [using `aria-describedby`](https://developer.paciellogroup.com/blog/2018/09/describing-aria-describedby/)
  allow people who use assistive technology to more easily understand the
  difference between the input and the error message associated with it.
- Make sure that error, warning, and success states are not visually
  communicated by just color. People who are color blind, who have other low
  vision conditions, or different cultural understandings for color may not
  see the state change, or understand what kind of feedback the state
  represents if color is the only indicator.

#### Media

- Make sure that media does not autoplay. Unexpected video and audio can be
  distracting and disruptive, especially for certain kinds of cognitive
  disability such as ADHD. Certain kinds of autoplaying video and animation
  can be a trigger for vestibular and seizure disorders.
- Ensure that media controls use appropriate markup. Examples include making
  sure an audio mute button has a
  [pressed toggle state](https://www.w3.org/WAI/PF/aria/states_and_properties#aria-pressed)
  when active, or that a volume slider uses `<input type="range">`.
- Check to see that all media can be paused. Provide a global pause function
  on any media element. If the device has a keyboard, ensure that pressing
  the `Space` key can pause playback. Make sure you also don't interfere
  with the `Space` key's ability to scroll the page/view when not focusing
  on a form control.

#### Video

- Confirm the presence of captions. Captions allow a person who cannot hear
  the audio content of a video to still understand its content.
- Remove seizure triggers. Certain kinds of strobing or flashing animations
  will trigger seizures.

#### Audio

- Confirm that transcripts are available. Transcripts allow people who cannot
  hear to still understand the audio content. It also allows people to digest
  audio content at a pace that is comfortable to them.

#### Appearance

- Check your content in specialized browsing modes. Activate modes such as
  [Windows High Contrast or Inverted Colors.](https://www.a11yproject.com/posts/operating-system-and-browser-accessibility-display-modes/)
  Is your content still legible? Are your icons, borders, links, form fields,
  and other content still present?
  Can you distinguish foreground content from the background?
- Increase text size to 200%. Is the content still readable? Does increasing
  the text size cause content to overlap?
- Double-check that good proximity between content is maintained. Use
  [the straw test](https://scottvinkle.com/blogs/work/proximity-and-zoom) to
  ensure people who depend on screen zoom software can still easily discover
  all content.
- Make sure color isn't the only way information is conveyed. Can you still
  see where links are among body content if everything is grayscale?
- Make sure instructions are not visual or audio-only. Use a combination of
  characteristics to write cues, particularly the actual names of sections
  and elements, rather than just descriptions like location ("on the right")
  or audio ("after the tone").
- Use a simple, straightforward, and consistent layout. A complicated layout
  can be confusing to understand and use.

#### Animation

- Ensure animations are subtle and do not flash too much. Certain kinds of
  strobing or flashing animations will trigger seizures. Others may be
  distracting and disruptive, especially for certain kinds of cognitive
  disability such as ADHD.
- Provide a mechanism to pause background video. Background video can be
  distracting, especially if content is placed over it.
- Make sure all animation obeys the `prefers-reduced-motion` media query.
  Remove animations when the “reduce motion” setting is activated. If an
  animation is necessary to communicate meaning for a concept, slow its
  duration down.

#### Color contrast

- Check the contrast for all normal-sized text. Level AA compliance requires
  a contrast ratio of 4.5:1.
- Check the contrast for all large-sized text. Level AA compliance requires
  a contrast ratio of 3:1.
- Check the contrast for all icons. Level AA compliance requires a contrast
  ratio of 3.0:1.
- Check the contrast of borders for input elements (text input, radio buttons,
  checkboxes, etc.). Level AA compliance requires a contrast ratio of 3.0:1.
- Check text that overlaps images or video. Is text still legible?
- Check custom `::selection` colors. Is the color contrast you set in your
  [`::selection` CSS declaration](https://developer.mozilla.org/en-US/docs/Web/CSS/::selection)
  sufficient? Otherwise someone may not be able read it if they highlight it.

#### Mobile and touch

- Check that the site can be rotated to any orientation. Does the site only
  allow portrait orientation?
- Remove horizontal scrolling. Requiring someone to scroll horizontally can
  be difficult for some, irritating for all.
- Ensure that button and link icons can be activated with ease. It's good to
  make sure things like hamburger menus, social icons, gallery viewers, and
  other touch controls are usable by a wide range of hand and stylus sizes.
- Ensure sufficient space between interactive items in order to provide a
  scroll area. Some people who experience motor control issues such as hand
  tremors may have a very difficult time scrolling past interactive items
  which feature zero spacing.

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
  `such a thing`, `and so does`, `likewise`). [Vale](https://vale.sh/) refuses
  each of these shapes in Rust (rules in `.vale/DispatchR`). In Markdown, Vale
  refuses the repeated possessive, the defending words, the claims that go out
  of date, and the sentences that point back.
- **A test's name says what it proves.** Comment a test only to say where its
  expected values came from, such as a captured message.
- **Use a serial comma** before the last item of a list of three or more, as
  in "trains, cars, and track". Vale refuses a list without one in Rust and
  in Markdown.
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
