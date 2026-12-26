# Screen check

A developer tool that opens a page in a real browser and checks that every
screen holds up at phone, tablet, and desktop sizes, in both looks, and in
light and dark. It also checks every screen against WCAG 2.2 level AA. On every
change, the automatic checks use this tool to check Dispatch-R's web page. You
can also check a design mockup.

## Coverage

For each page, the tool visits the start page and every `#view` the page links
to. It visits each of them in every look and every theme (light, dark, and high
contrast, with reduced motion requested), at 320, 360, 390, 412, 600, 768,
1024, 1280, and 1920 pixels wide, and on a phone held sideways (844x390 and
915x412). At every size it also opens each menu and picker, each control marked
`data-opens`, the first row of each list, and a few other controls, and checks
that opened state again, with the emergency stop.
What does not depend on colors is checked in light only, since the other
themes draw the same page in other colors: on/off controls, typing, card
corners, and swipes at every size, and at 320 and 1280 pixels every control
clicked, hovered, and tabbed to.
It then repeats the layout at 200% zoom and with WCAG text spacing applied,
and with each setting and each switched-off module.
The reading settings (text size, font, and spacing, found from the
`data-setting` controls on the page) are tried in every combination, on
every view at 320, 390, and 1280 pixels (these widths are its own, whatever
`--widths` or `--quick` say), in light, in each look. The layout checks,
`truncate`, `part-over-text`, and `decoration-over-text` run with nothing set and again with each
combination, and only a problem that is new under a combination is reported, as `reading-settings`,
with the check in brackets before its text. A problem on several views, opened states, or
combinations is reported on one line. The line gives the first place, the first combination (such as
`settings:dr-text=150,dr-font=dyslexic`), and a count of the other places. Each view's first six
openers (menus, pickers, and controls that open something, each clicked on a freshly loaded view) are
compared only at the largest combination, the last value of each key, to keep the run short; an
opened state shows only what its view does not already have, and a view with more openers gets a
`cut-short` problem. A reading key with no control found gets a `cut-short` problem naming it, and if
none is found there is no sweep. `--quick` tries only the first and last value of each key.

Each problem is printed on one line, as seven tab-separated fields (the check's name is the sixth),
then a count. If anything is wrong, the tool exits with status 1. Slow-phone speed (`slow`) is not judged under `--jobs`: it runs after the rest with one worker, because other work on the machine would slow the page. A scroll or resize listener that forces layout is not detected statically (it cannot be told reliably); the frame times of the fling show its effect instead.

A full run takes
a long time (a page with a dozen views: well over an hour); use `--quick` while you work.

## Running the tool

Install once ([Python](https://www.python.org/) 3.10 or newer, [Node](https://nodejs.org/) 22.22 or newer; [reg-cli](https://github.com/reg-viz/reg-cli) needs at least 22.12):

```sh
python -m venv .venv && . .venv/bin/activate
pip install -r tools/screen-check/requirements.txt
python -m playwright install chromium firefox webkit     # on Debian or Ubuntu, add --with-deps
npm ci --prefix tools/screen-check/lint   # axe-core, the linters, Lighthouse, Alfa, odiff, reg-cli, and more, pinned
```

Then, from the repository root:

```sh
python tools/screen-check/check.py path/to/*.html                       # everything
python tools/screen-check/check.py path/to/page.html --quick                     # phone 412 and desktop 1280 only
python tools/screen-check/check.py http://localhost:8080/ --simulated --widths 320,1280 --looks real --checks estop,touch-target
python tools/screen-check/check.py path/to/page.html --quick --sheet /tmp/sheet   # also a contact sheet
python tools/screen-check/check.py path/to/page.html --browser firefox           # or webkit, for Safari
python tools/screen-check/check.py --list-checks
```

To check Dispatch-R's web page, first build the page as
[its README](../../crates/dispatchrr-web/README.md) describes. The Find page needs a list of cars and
locomotives, but the server below only hands out files. Copy the page and add a made-up list before
you start the server:

```sh
mkdir -p /tmp/web-page/api/v0/equipment
cp -r target/dx/dispatchrr-web/release/web/public/. /tmp/web-page
cp crates/dispatchrr-inventory/tests/made-up-list.json /tmp/web-page/api/v0/equipment/items
```

Then run these commands in two terminals:

```sh
python -m http.server 8080 --bind 127.0.0.1 --directory /tmp/web-page
python tools/screen-check/check.py http://127.0.0.1:8080/ --simulated --contract crates/dispatchrr-web/screens.json --skip reading-settings
```

The second command checks the page in one browser. The automatic checks run the
command again with `--browser firefox` and with `--browser webkit`.

When you add a control to the page, add its `data-control` id to `crates/dispatchrr-web/screens.json`.

`--jobs N` splits the work (one item per size, theme, and look, then one per
look for the once-per-page steps) across N browsers working at once; the
default is half the CPUs. Problems from every browser are merged into one report
and one summary. Before calling a page clean, run the full sweep as well as `--quick`.

A run prints one line per problem per place it happens, which can be thousands
of lines. A line has seven tab-separated fields: page, sizes, theme, look, view (with what
was done on it, such as `after a > b` or `state:empty`), check, text. `--from-output` reads them
back. It skips the count and the notes, and stops with an error on any other line that does not have seven fields. `--summary <file>` also writes the problems deduped into one group per
(check, view, element), with the sizes, themes, and looks where each occurs and
a count per check at the top; `--from-output <files...> --summary <file>` builds
the same summary from saved output (several files are merged, so runs split by
theme can be read together).

The source lint and [Lighthouse](https://github.com/GoogleChrome/lighthouse) do not depend on the theme, so they run only when
the light theme is asked for.

A page given as a web address is refused unless `--simulated` is given too: the tool presses every control
it finds, taps some twice on purpose, and would drive real trains through a server connected to a command
station. Give it only for a server running against a simulated command station.

Options: `--browser`, `--jobs`, `--widths` (sizes, `WIDTH` or `WIDTHxHEIGHT`), `--quick`, `--simulated`, `--themes`,
`--looks`, `--checks` (only these), `--skip`, `--times`, `--reading-keys` (the reading settings' storage keys), `--sheet <folder>` (a contact sheet
of every view at 320, 412, 768, and 1280, as reg-cli's HTML report, written
outside the repository), `--deep-widths`, `--summary`, `--from-output`, and the storage keys in the page
contract below.

A page file with no doctype (a fragment that a host page completes)
is wrapped in a minimal document by the tool, so it renders in standards mode
like the real thing. Its `lang` is then the tool's, so `lang` is not checked.

### Browsers

Every screen must work in the three major browser engines and use only web
features that are widely available (ACC-12). Each run of the tool opens the page
in one engine. Pick the engine with `--browser`:

- `chromium` uses [Chromium](https://www.chromium.org/). Chrome and Edge are
  built on this engine. A run without `--browser` uses Chromium too.
- `firefox` uses [Gecko](https://developer.mozilla.org/en-US/docs/Glossary/Gecko).
  [Firefox](https://www.firefox.com/) is built on this engine.
- `webkit` uses [WebKit](https://webkit.org/). Safari is built on this engine.

[Playwright](https://playwright.dev/) installs all three. On Linux, Playwright
needs Debian or Ubuntu.

Firefox and WebKit cannot run `alfa`, `color-blind`, `layout-shift`,
`lighthouse`, `slow`, or `swipe-scroll`, because those checks use tools or
measurements that only Chromium has. WebKit cannot run `forced-colors` either,
because Safari has no forced colors mode. To print the checks that an engine can
run, use `--list-checks` with `--browser`.

Each engine draws text a little differently. If you save pictures with
`--baseline`, give `--compare` the same `--browser`.

To try a page in an engine yourself, open the page at any window size:

```sh
python -m playwright open -b webkit --viewport-size "390, 844" path/to/page.html
```

The web features that the page may use are checked too:

- `too-new` refuses CSS, elements, and attributes that
  [Baseline](https://web.dev/baseline) does not list as widely available.
- The automatic checks refuse a page that needs a newer WebAssembly feature.
- TODO: refuse browser calls that are not on that list. The screens are written
  in [Rust](https://www.rust-lang.org/), so the linters for web pages do not see
  the calls.
- TODO: run `too-new` on menus and dialogs that a page builds only when they are
  opened.

### Source lint (html-validate, stylelint)

Before any browser starts, the tool lints the page file with
[html-validate](https://html-validate.org/) (markup: duplicate ids, misused
ARIA, redundant roles, elements with a native equivalent) and
[stylelint](https://stylelint.io/) with plugins for tokens
(`declaration-strict-value`), logical properties, slow animation properties, and
accessibility (outline removal, justified text, and motion without a
reduced-motion query). They are pinned in `lint/package.json`; install once with
`npm ci --prefix tools/screen-check/lint` (needs Node 22.22 or newer). Without
them the run stops and prints how to install them, as it does for every other outside tool. Findings print as `html-validate:<rule>` and `stylelint:<rule>`, on the view
`#source`, with the line number; `--checks html-validate,stylelint` runs only these and takes seconds. A CSS syntax error
stops stylelint at that file (the browser also ignores the broken rule). They
judge the source; the rendered checks judge what is drawn, so both are kept.

### web-vitals

Layout shift and the time a tap takes to show (interaction to next paint) are measured by Google's
[web-vitals](https://github.com/GoogleChrome/web-vitals) library (attribution build, pinned in `lint/package.json`),
which the tool injects before any script on the page runs, not by our own
arithmetic. Long tasks, which the library does not report, are judged by `slow`.

### IBM Equal Access

`equal-access` injects [accessibility-checker-engine](https://github.com/IBMa/equal-access) (`ace.js`, Apache-2.0,
pinned in `lint/package.json`) next to axe and reports its definite failures (not "needs review") at 412 and 1280,
as `equal-access:<rule-id>`. These engines read a page differently, so each finds things the other misses, and
both run. Our own `new-tab` stays, because the Equal Access rule for new tabs only ever asks for a review.

### axe-core

The `axe` check runs [axe-core](https://github.com/dequelabs/axe-core) with the
`wcag2a`, `wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`, and `best-practice` tags. The tool does
not contain axe-core. `lint/package.json` pins the `axe-core` package (`npm ci --prefix
tools/screen-check/lint`). The tool injects the package's script into each page.
axe-core is under MPL-2.0, which CONTRIBUTING.md accepts for unmodified use. The
tool uses axe-core unmodified, and Dispatch-R does not ship or link it. Each violation prints as
`[axe:<rule-id>] <target> <help>`. In the contrast theme the `wcag2aaa` set is added, which brings axe's
enhanced contrast rule (7:1; 4.5:1 for large text).

If axe already checks something, the tool does not check it again. For example, axe checks that every control has a name, that the page has landmarks and states its language, and that every image has alt text. It also checks the contrast of text on a plain background.

Still home-grown, because they are project rules or axe cannot test them: the
44px `touch-target` and 8px `tap-spacing` (axe's `target-size` only asks for
24px), `icon-only`, hover contrast (`hover-selected`), focus indicators, tab
order, and every check named in the rules of this project (emergency stop,
home, parity, looks, units, modules, surfaces, wording, and the rest).
Layout shift stays with web-vitals on every view, and long tasks with `slow`; Lighthouse (below)
measures only the start view as it loads.

### Lighthouse

`lighthouse` runs Google's [Lighthouse](https://github.com/GoogleChrome/lighthouse) (13, pinned in `lint/package.json`)
once per page, on the served page, with its phone emulation (412 wide), in
the Chromium that Playwright installs. Only the audits that judge how a page
holds up on a phone run (`AUDITS` in `screencheck/lighthouse.py`): the
viewport, script that forces layout, non-composited animations, document
size, pictures (resolution, aspect ratio, missing sizes), fields
that refuse paste, and deprecated features. Each failure prints as `lighthouse:<audit>`. It takes about 15 seconds a
page and runs in quick runs too. Lighthouse 13 has no passive-listener, font-size, or tap-target audit any more, so
`min-text` and `touch-target` stay ours, and scroll-blocking listeners are not reported by anything; its
accessibility audits are axe, which runs already. Its views are addresses of one document, so the start view stands
for all; it checks the page's default look.

### Siteimprove Alfa

`alfa` runs [Alfa](https://github.com/Siteimprove/alfa)'s implementation of the W3C ACT rules (pinned in
`lint/package.json`) on every view at 412 and 1280, once per look: focus visible (SIA-R65), target size 44px (R111)
and 24px or spaced (R113), and text spacing locked with `!important` in a style attribute (R91 to R93). Alfa reads
the page through its own CSS cascade, so it judges the focused look of every control without pressing Tab. It runs
`lint/alfa.mjs` in Node, so it needs `node` on the path. The script drives the same Chromium build through Node
Playwright. Each finding prints as `alfa:sia-r<n>`. A target-size finding (R111, R113) for a target whose covered
part lies under pinned chrome (a fixed or sticky bar) is dropped, as axe's `target-size` is. The target
is only scrolled under the bar. If Alfa fails on a view, that view gets a `tool-error` with Alfa's message and the other views are
still checked. Our own `focus`, `touch-target`, and `text-spacing` stay, because Alfa covers none of them fully: R65 takes any
change of text color as a focus indicator and cannot see a focus style set by script, where `focus` compares
how a control looks before and after a Tab press reaches it; R111 exempts controls inside a line of text and checks only views as loaded, where
`touch-target` asks 44px of every control in every opened state; R91 to R93 judge only style attributes, where
`text-spacing` applies the spacing and looks for what breaks. Our own `skip-link` stays too. Alfa's R87 accepts some
skip links that stay off the screen. R87 also asks for a skip link on a page whose first control is in `main`.

## The checks

The table is generated from `CHECKS` and `WCAG` in `screencheck/checklist.py` (a unit test keeps
it in step; `--list-checks` prints the names). The third column is the WCAG 2.2 success
criterion the check covers.

<!-- checks-table:start -->
| Name | Problem | WCAG 2.2 |
|---|---|---|
| `clipped` | text cut off by its own box or by a frame around it | 1.4.4, 1.4.10 |
| `edge` | anything past, or within 8px of, the window edge | 1.4.10 |
| `sideways` | the page scrolls sideways | 1.4.10 |
| `table-scroll` | wide content that needs sideways scrolling at 768px and up | 1.4.10 |
| `overlap` | text or controls drawn over each other | 1.4.4, 1.4.12 |
| `native-select` | a native select or option element | (project rule) |
| `min-text` | text under 14px on a phone | 1.4.4 (project rule) |
| `touch-target` | a control under 44x44px | 2.5.8 (24px minimum); the project asks 44px, which is stricter |
| `tap-spacing` | neighboring controls closer than 8px | 2.5.8 |
| `icon-only` | a control with no visible words | 2.5.3, 1.1.1 |
| `control-id` | a control with no data-control id | (project rule) |
| `estop` | the emergency stop overlapping an open menu or sheet, not visible, too small, disabled, smaller than another control on a throttle view, covered, not pinned to the bottom of the window (within 24px), above the first heading of the main content, or in a desktop (1000px and up) strip over 96px tall; also when it is in only one look | 2.4.11 (project rule) |
| `parity` | a look's controls differ from the page's contract (<page>.screens.json) | (project rule) |
| `blank-start` | a page that shows no text while its program loads. The check holds back the WebAssembly file, and then looks for text on the page | (project rule) |
| `look-persists` | the chosen look changes when moving between views or reloading | 3.2.4 (project rule) |
| `settings-persist` | a look, theme, or other setting that the page saves before anyone changes it. The check also tries every option in the settings, one at a time. It clicks the option, opens another view, and then loads the page again. The page must still have that option saved, and the settings must show it as picked | (project rule) |
| `setting-shows` | a look or theme that does not show right away when a person picks it, or that is gone after the page loads again. The check compares the colors and fonts on the page. If two looks or two themes have the same colors and fonts, the check reports them too | (project rule) |
| `dead-control` | a control that changes nothing when clicked | 2.1.1, 4.1.2 |
| `whole-card` | clicking a card's corner does not do what its one control does | 2.5.8 (project rule) |
| `opens-in-view` | something a control opens appears off screen | 2.4.3, 3.2.2 |
| `popup-near` | a menu opens more than 24px from its control (a pinned emergency stop strip between them is not counted), or a phone sheet is see-through | 1.4.13, 2.4.3 |
| `topbar` | the phone top bar is over 64px tall. The limit grows with the text size | (project rule) |
| `home` | no Home control on screen without scrolling, or it does not reach home | 2.4.5, 3.2.3 |
| `units` | the wrong unit system showing | (project rule) |
| `module-off` | a switched-off module leaves something behind | (project rule) |
| `empty-space` | a blank area 80px or more tall in the main column | (project rule) |
| `long-list` | more than 25 list rows at once | (project rule) |
| `copy` | forbidden wording on screen, including parentheses in picker labels, list rows, and cards (rules in `js/rules.js`; `data-copy-ok` allows one) | (project rule) |
| `retired-words` | a phrase on the retired list | (project rule) |
| `weekday` | a model date without a weekday | (project rule) |
| `motion` | endless animation with reduced motion requested | 2.3.3, 2.2.2 |
| `focus` | a control that shows nothing when it has keyboard focus | 2.4.7 |
| `keyboard` | a control Tab cannot reach, a focus trap, a tab order that jumps up within a column (a jump to the next column on the right is fine), or a menu Escape does not close | 2.1.1, 2.1.2, 2.4.3 |
| `hover-selected` | hovered or selected text with too little contrast | 1.4.3 |
| `surface` | controls or text drawn straight on the page background, with no data-surface under them | 1.4.3, 1.4.11 (project rule) |
| `field-edge` | a text field whose border or fill is not 3:1 against what is around it, so an empty one cannot be seen | 1.4.11 |
| `stamp` | an ink stamp not fully inside its surface | (project rule) |
| `repeat` | the same text twice in a row or card, a code (`data-value`) said again beside it ("A1" next to "Box A1"), or repeated log entries | (project rule) |
| `entity-name` | the same thing shown under different names | 3.2.4 |
| `size-outlier` | a card much taller or shorter than the others in its row | (project rule) |
| `value-style` | one type of value drawn in different styles | 3.2.4 |
| `status-words` | a status shown without words | 1.4.1 |
| `truncate` | text cut with an ellipsis where not allowed | 1.4.4, 1.4.10 |
| `no-network` | a request to another host; every request and web socket to a server other than the one the tool starts is also stopped unless --simulated is given | (project rule) |
| `layout-shift` | layout shifting after load | (project rule) |
| `html-validate` | markup problems in the page source, found before the browser starts (shown as html-validate:<rule>): duplicate ids, misused ARIA, redundant roles, elements with a native equivalent, unlabeled form controls, tables with no caption | 1.3.1, 4.1.1, 4.1.2 (markup that assistive technology reads) |
| `stylelint` | CSS problems in the page source (shown as stylelint:<rule>): raw colors and fonts where a token belongs, syntax errors, physical instead of logical properties, slow animation properties, outline removed, justified text, and motion without a reduced-motion query | (project rule) |
| `too-new` | HTML or CSS that is too new to work in every common browser. The tool uses the Baseline list of widely available features, and checks each page and its stylesheets after the page's scripts have run | (project rule) |
| `equal-access` | IBM Equal Access rule failures at 412 and 1280 (ace.js, definite failures only; shown as equal-access:<rule>), a second opinion beside axe | many: the WCAG 2.2 A and AA success criteria the IBM rules map to |
| `axe` | every rule of axe-core's WCAG 2.0, 2.1, and 2.2 A and AA sets (shown as axe:<rule>) | many: 1.1.1, 1.3.1, 1.4.3, 2.4.x, 2.5.8, 3.1.1, 4.1.2, and the rest of the axe-core WCAG 2.0, 2.1, and 2.2 A and AA rules |
| `announce` | a state change that is not announced in the data-announce live region | 4.1.3 |
| `reflow` | clipping or sideways scroll at 200% zoom (a 640px window) | 1.4.4, 1.4.10 |
| `text-spacing` | clipping or overlap when WCAG text spacing is applied | 1.4.12 |
| `focus-not-obscured` | a focused control hidden under a sticky bar or the pinned emergency stop | 2.4.11 |
| `affordance` | a control that looks like plain text, or has no pointer cursor (nothing flat is clickable) | (project rule: nothing flat is clickable) |
| `visual-diff` | a view whose pixels changed against a saved baseline (--baseline, --compare), apart from anti-aliased edges | (project rule) |
| `aria-snapshot` | a view whose accessibility tree (roles, names, states, link targets) changed against a saved baseline (--baseline, --compare); Playwright's ARIA snapshot, matched strictly | 1.3.1, 4.1.2 (a change for a person to review) |
| `forced-colors` | a control with no boundary, or a state that looks the same, with forced colors on | 1.4.1, 1.4.11 |
| `color-blind` | states that differ only by color and look alike under a color-vision simulation | 1.4.1, 1.4.11 |
| `fixed-covers` | content hidden under a fixed or sticky bar (top bar, tab bar, pinned emergency stop) at the top or bottom of the scroll | 2.4.11, 1.4.10 (project rule: nothing reachable is scrolled out of reach) |
| `nav-once` | one destination shown in two navigation groups at once | 3.2.3 (UX foundation: navigation appears once) |
| `order` | regions (data-region) not in the order the contract lists, on a phone | 1.3.2, 2.4.3 (project rule) |
| `component-style` | the same data-component drawn in different styles on different pages | 3.2.4, 1.3.1 (UX foundation: a value looks like what it is, everywhere) |
| `replayed-animation` | a click or a typed character that restarts an animation on a container of the control or across most of the view (the view was rebuilt) | (project rule) |
| `same-job-same-component` | on/off controls that use different components, have no data-component, are not role=switch, or show no name; or one that does not flip, or shows no state text that changes, when activated | (project rule) |
| `swipe-scroll` | on a phone, a swipe that starts over the content and does not scroll the page, or a sideways swipe near a sideways scroller that does not move it (touch-action none on a panel); areas that are dragged on purpose are marked data-drag | (project rule) |
| `focus-kept` | a text field that loses the focus or the caret after a typed character | (project rule) |
| `double-tap` | two quick clicks on a `data-submits` control give a different result than one | 3.3.4 (project rule) |
| `states` | a declared state (empty, error, offline, ...) that renders nothing distinct, or breaks the layout | (project rule) |
| `own-title` | two views with the same page title, which look alike in browser tabs and sound alike in a screen reader | 2.4.2 |
| `nav-consistency` | the job list (`data-nav-level="job"`) differs between pages given together: jobs, labels, order, icons, or enabled and disabled state | 3.2.3 (UX foundation) |
| `pixel-contrast` | text over a background image or gradient too faint. The background is photographed with the text hidden, and the text color must reach 4.5:1 (3:1 large; 7:1 and 4.5:1 in the contrast theme) against the worst 3% of the pixels under it (so thin ruled lines are caught); axe contrast results it left undecided count as failures unless this clears them | 1.4.3, 1.4.6 |
| `attached` | an element with `data-part-of="<selector>"` (a tab of a sheet, a stub of a tag, a pencil on a record) farther than 2px from the box of the object it belongs to | (project rule) |
| `ruled-align` | text on a surface marked `data-ruled="<pitch>"` whose line baselines are more than 3px from a rule (rules at `data-ruled-offset`, or the top padding plus the CSS background position, then every pitch) | (project rule) |
| `scroll-cue` | something that scrolls sideways on a phone with no visible cue (`data-scroll-cue` on a fade or chevron inside or beside it, or `data-scroll-ok="<reason>"`) | 1.3.4, 2.4.7 |
| `filter-default` | a filter (`data-filter`) that does not start at All or empty, without `data-default-reason` | (project rule) |
| `broken-word` | one word whose letters land on two lines (not hyphenated, not `data-break-ok`) | 1.4.4, 1.4.10 |
| `narrow` | text squeezed into a column so narrow that it reads one or two words per line: its lines average under 8 characters and its box holds under 12, or under 70% of what a full-width line holds at these settings, whichever is less (two words on two lines are allowed when the box holds at least 8 characters, or at least 70% of a full-width line if that is fewer) | 1.4.4, 1.4.10, 1.4.12 |
| `reading-settings` | a layout problem that appears once a reader changes the text size, font, or spacing in the settings on the page. The tool runs every layout check at phone and desktop sizes, along with `truncate`, `part-over-text`, and `decoration-over-text`. The tool tries every combination of those settings. When every setting is at its largest, it also clicks the openers on each view. Each problem is shown as `[check] text`, with the first combination that caused it | 1.4.4, 1.4.10, 1.4.12 (UI-39, the reading settings) |
| `decoration-over-text` | a decoration (a pseudo-element with content, or an aria-hidden or `data-decoration` element) painted over text in the same card | 1.4.3 |
| `slow` | on a slow phone (CPU 4 times slower, 412 wide): a view that takes over 300ms to settle, a task over 100ms while a fling decays over 1.5s, any frame over 33ms during that fling, or a tap on a button, link, tab, menu item, or field that takes over 200ms to show (the emergency stop over 50ms); budgets are at the top of `screencheck/speed.py`; always run alone, after everything else, with one worker. To see how close a passing view is to the budget, add `--times` | 2.2.2 (project rule) |
| `align-consistent` | neighboring buttons of the same type that align their text differently. Buttons are the same type if they share a `data-component`, or a tag and classes. The check compares where the text is drawn, and allows a difference of 2px | 3.2.4 (project rule) |
| `dead-filter-option` | a choice in a filter (`data-filter`, not `data-filter-new`) that leaves the results empty; results are marked with `data-result-count` or `data-results` | (project rule) |
| `phone-font` | layout problems (cut off, overlapping, past the edge, broken words) that appear on a 360 or 412 phone once system fonts are replaced by Roboto, at 100%, 130%, and 200% text; the font (SIL Open Font License) is downloaded once into the user's cache, checked by hash, and never stored in the repository | 1.4.4, 1.4.10 |
| `cut-short` | part of a page that the tool did not check. The tool prints the reason. For example, clicking through the view took too long, the page has too many views, or the view stayed blank | (the tool, not the page) |
| `tool-error` | part of the work the tool could not finish (the browser closed or timed out, twice); the failed item is tried again once with a fresh browser, and each worker's browser is replaced after 25 items | (the tool, not the page) |
| `words` | wording that the glossary or words.json rules out | (project rule: the glossary) |
| `help-text` | a control's help entry (`data-help`) that points at the screen, switches, opens, or shows help, a tour, a view, a look, the settings, or the rule book instead of saying what it is, walks through steps, lists items after a colon, sells the feature, describes the reader, trails off into a second clause, makes an object talk, ends on a short command, uses a dash, or runs past two sentences or 25 words; nothing excuses one (rules in `screencheck/help_text.py`) | (UX foundation: help text) |
| `duplicate-action` | two controls in one view with the same name or the same target | (project rule) |
| `content-first` | on a phone the content starts below the top third, or the view tabs wrap onto two rows | (project rule) |
| `raw-link` | a link left in the default style of the browser | (project rule) |
| `autofocus` | a control outside a dialog or popover that takes keyboard focus as the page loads | 2.4.3 |
| `tooltip-only` | words that show only in a `title` tooltip, which touch and keyboard users never see (a frame's title is its name, so it is allowed) | 2.1.1 |
| `skip-link` | controls before the main content with no skip link in front of them, or a skip link that is covered or out of view when it has focus | 2.4.1, 2.4.7 |
| `new-tab` | a link that opens a new tab without a warning (put `data-new-tab` on the warning) | (project rule) |
| `text-outside-box` | text sticking out of its control, card, or tile | 1.4.4, 1.4.10 |
| `part-over-text` | a painted part (a toggle, a bar, a picture) lying over text in the same control | 1.4.3 |
| `field-hint` | an empty field with no hint, a search field whose hint does not end in an ellipsis, or a hint wider than its field | 3.3.2 |
| `long-language` | layout problems that appear with other shapes of text, before translation files exist: **long** (the pseudo-localization library's accented text, grown as translation grows it: labels up to 10 characters to three times, running text by a third), **right to left** (its bidi text, with the page set to `dir=rtl`), **short** (each text one to three CJK characters, where controls must still meet the minimum size and CJK must not draw as boxes), and **tall** (stacked marks above and below, as in Thai: letters whose ink is clipped by their box or line height are reported as `ink-clipped`); runs at 360 and 412, and each finding names the text shape that caused it. If a word is marked `translate="no"`, the check leaves it as it is in all four shapes. Mark each road name this way | 1.4.4, 1.4.10 (the translation rules) |
| `console` | console errors and uncaught exceptions | (project rule) |
| `lighthouse` | Google Lighthouse's mobile audits on each page's start view, on an emulated phone (shown as lighthouse:<audit>): no phone viewport, script that forces layout, animations that are not composited, an oversized document, pictures that are blurry, squashed, or unsized, fields that refuse paste, deprecated features | 1.4.4, 1.4.10 (viewport), 2.2.2 (project rule: speed) |
| `alfa` | Siteimprove Alfa's ACT rules at 412 and 1280 on every view (shown as alfa:<rule>): a control with no focus indicator in any style (SIA-R65), a target under 44px (R111) or under 24px and crowded (R113), text spacing locked with !important in a style attribute (R91 to R93) | 2.4.7, 2.5.5, 2.5.8, 1.4.12 |
<!-- checks-table:end -->

`touch-target` and `tap-spacing` both cover target size: WCAG 2.5.8 asks 24px,
and the project asks 44px, so `touch-target` is the stricter. Content that scrolls under a bar in the middle of a page is normal, so `fixed-covers` judges the top and the bottom of the scroll only. `orientation`
(1.3.4) is covered by the two phone-sideways sizes, on which every check runs.

The checks that run inside the page are in `js/`. Each file there covers one subject, such as phones or components. They follow the project's style by hand: a bad condition is an early exit, nesting stays shallow, and nothing is printed to the console. [Prettier](https://prettier.io/) (pinned, in the automatic checks) keeps the formatting.

To add a check, write a method in `js/` that returns `[name, text]`
pairs and call it from `scan()` or `extra()` (or write a step in `screencheck/` and add it to `LOOK_STEPS` in `screencheck/jobs.py`), then
add one line to `CHECKS` and one to `WCAG` in `screencheck/checklist.py`; the table above is generated from them.

### What a program cannot judge

These WCAG criteria need a person to look: captions and descriptions for any
audio or video (1.2.x), whether alt text and names are meaningful (1.1.1,
2.4.6), whether the reading order of a drawing such as a track diagram makes
sense (1.3.2), non-text contrast of drawn parts (1.4.11), whether instructions
rely on shape or position (1.3.3), whether error messages explain how to fix the
problem (3.3.1, 3.3.3), whether help and navigation are consistent between
views (3.2.3, 3.2.6), whether a gesture has a simple alternative (2.5.1, 2.5.7),
whether a pointer action can be cancelled (2.5.2), whether anything
has to be entered twice (3.3.7), and accessible sign-in (3.3.8). The tool also
does not try every combination of hover and pressed states.

## Visual diffs, accessibility trees, and contact sheets

`--baseline <folder>` saves a screenshot and the accessibility tree of every view in every look and theme
at 412 and 1280 pixels, as `<folder>/<page>/<look>-<theme>-<size>-<view>.png` and `.aria.yml`. A later run with
`--compare <folder>` reports:

- `visual-diff`: views whose pixels differ at all, compared by
  [odiff](https://github.com/dmtrKovalenko/odiff) (pinned in `lint/package.json`), which skips anti-aliased edges.
- `aria-snapshot`: views whose accessibility tree changed (roles, names, states, link targets): Playwright's
  [ARIA snapshot](https://playwright.dev/python/docs/aria-snapshots), matched
  by `to_match_aria_snapshot`, which comes with Playwright. A baseline file
  starts with `/children: deep-equal`, so an added element is a
  change as well as a missing one; it is plain YAML and may be edited by hand, for instance a name that changes by
  itself (a clock) written as a `/regex/`. The problem line shows the first changed lines, `-` gone and `+` new. Our
  structure checks stay beside it: `parity` judges `data-control` ids, which are not in the tree,
  `order` judges where regions are drawn, and `nav-consistency` compares pages with each other and needs no baseline.

`--sheet <folder>` writes [reg-cli](https://github.com/reg-viz/reg-cli)'s HTML report (`index.html`) of every view's
screenshot at 320, 412, 768, and 1280; with `--compare` each is set beside its baseline with a difference picture, a
slider, and a blink view, changed views first. The problems are in the tool's output and `--summary`, not on the
sheet. Baselines are kept outside the repository.

Rows of a list or menu and links in a bar are judged by a softer rule: a
hairline border, a faint fill, a chevron, or an icon is enough; anything else
must have a border, fill, raised shadow, or underline that stands out. In
`tap-spacing`, siblings of one class (rows and chips of one list) are not compared.
Large ones need no gap, and `touch-target` catches small ones.

The `affordance` check enforces "Nothing flat is clickable, and nothing
clickable is flat" from `docs/design/ux-foundation.md`: in its idle state a
control needs a visible border, a fill, a raised shadow, or an underline, and
must not look like plain text on its surface. The check accepts
radio buttons, checkboxes, and sliders that have the browser's built-in look.

## The page contract

A page works with the tool if it follows these rules. Each rule asks for a plain HTML
attribute or a storage key, so the real interface can follow them too.

- **Views.** Every view has its own address, a `#hash`, linked from the page
  with `<a href="#name">`. The tool finds views by following those links.
- **Loading.** A loading screen carries `aria-busy="true"`. The tool starts its
  checks after the loading screen is gone.
- **Looks.** `data-looks="real friendly"` on the root lists every look the page offers (`--looks` overrides); any number is allowed. A person's look is read from `localStorage`. The default keys are
  `dr-look` and `dr-shell-look` (the look the person chose), with
  `dr-shell-look-board` and `dr-shell-defaultlook` also set for the shell mockup.
  Values are the look names, `real` and `friendly` by default.
- **Controls.** Every control carries `data-control="<stable id>"`: the same id
  for the same control in every look, whatever its label or shape. Ids of
  repeated rows must differ per row.
- **The screens contract.** `<page>.screens.json` beside the page (or `--contract`)
  lists each view and the `data-control` ids it must have:
  `{"views": {"#home": ["id", ...]}}`. Every look, whatever its number, must have
  exactly that set on each view (seen over all sizes and themes). An entry may instead be
  `{"id": "code", "looks": ["real"], "reason": "why"}`: a control that
  only some looks have, for one that works differently in another look (same
  function, different flow). A top-level `"controls": {"code": {"looks": ["real"],
  "reason": "..."}}` map does the same for an id listed as plain text in `views`.
  Either way the control is required only in the listed looks and not allowed in
  the others. A new look
  (another region or era, say) is a separate module that passes by implementing
  the list and passing every check. `--write-contract` writes a first contract
  from the Friendly look as found now; after that it is edited by hand with the
  views.
- **Emergency stop.** `data-estop` on the emergency stop: showing, inside the
  window, at least 44x44 px, not covered, and never disabled, on every view that
  has one in either look, at every size, after scrolling to the bottom, and with
  any menu open. On a view showing a throttle (`data-region="throttle"`) it must
  also be larger than any other control. Its control is exempt from `dead-control`. `data-announces` on a
  control whose result a person must notice (power, connection, emergency stop,
  a radio call): clicking it must change the text of the `data-announce` region.
- **Announcements.** `data-announce` on one `aria-live` (or `role=status`,
  `alert`, `log`) region.
- **Popups.** A control that opens a menu or picker has `aria-haspopup` or
  `aria-expanded`. A control that opens or selects something else has
  `data-opens="<id or css selector of what it opens>"`.
- **Icons.** A control with only an icon has `data-icon-ok` and an `aria-label`.
- **Submits.** `data-submits` on a control that records something (a move, an arrival, a save, a radio call, a route, a grant). Two clicks 50ms apart must leave the same announced text and element count as one.
- **States.** The contract may list, per view, the states the page can show: `"states": {"#places": ["empty", "error", "offline"]}`. The page shows a state when `localStorage` `dr-state` (`--state-key`) holds its name. Each state must read differently from the normal view and from the other states, and keep the layout checks clean. Pages and views without declared states are skipped.
- **Parts.** `data-part-of="<selector>"` on a part of an object (a tab of a sheet, a stub of a tag, a pencil lying on a record); it must touch or overlap the box of the nearest ancestor or first element matching the selector, at every size. Tabs drawn differently are caught by `data-component="sheet-tab"` and `component-style`.
- **Ruled surfaces.** `data-ruled="<pitch in px>"` on paper with ruled lines, and `data-ruled-offset="<px from the top edge>"` when the rules are not at the top padding plus the background position. Each line of text's baseline must be within 3px of a rule.
- **Phone and drawings.** `data-scroll-cue` marks a fade or chevron showing that a sideways scroller scrolls; `data-scroll-ok="<reason>"` excuses one. `data-filter` on a select or picker (`data-filter-value=""` when it is not a select); `data-default-reason="<why>"` excuses a filter that does not start at All. `data-break-ok` allows a word to split. `data-decoration` marks a decorative element that is not aria-hidden. The bottom job bar is a `data-nav-level` group pinned to the bottom, and the emergency stop must sit directly above it. Drawn (SVG) text cut by the edge of its drawing is reported as `clipped`.
- **Filters.** `data-filter` on a select, or on a picker whose options carry `data-filter-option`; `data-filter-new` on a control that enters a new record (not a filter). The results are marked with `data-result-count` (a count) or `data-results` (the list of results), so an option that finds nothing can be told. Every option, up to 20 per filter, is tried.
- **More markers.** `data-dup-ok="<reason>"` excuses two controls with one name or target. `data-region="content"` marks where a view's content starts (else the first heading, list, or form after the view tabs), which must be in the top third on a phone, and `data-nav-level="view"` marks the view tabs, which must stay on one row. `data-hints='["...", "..."]'` on a field lists every hint it can show (rotating examples, other looks, or other states). The check measures each of them against the field, and it also measures the hint showing at each step of the click pass. When translation files exist, the check reads every language's strings for the field. `data-copy-ok` excuses an element from the wording checks.
- **Help.** `data-help="<entry>"` on a control holds the help it gives in the tour and in "What's this?", in the look showing; `help-text` judges every entry in the page on each view (in the light theme only, since the words are the same in every theme), and `data-copy-ok` does not excuse one.
- **Words.** `words.json` lists words the screens must not use (phrases and regexes, with what to say instead); every "Never called ..." in the glossary (`docs/design/ux-foundation.md`, section 7) with a phrase of two or more words is added. A new rule is one line there.
- **Regions.** `data-region="<id>"` on the main blocks of a view (the shell's engineer view: `loco-chips`, `cab`, `throttle`, `functions`, `readings`, `radio`). The contract may list, per view, an `order` at its top level, `"order": {"#engineer": ["loco-chips", ...]}`; on a phone the regions' top edges must come in that order.
- **Keyboard order.** `data-keyboard-spatial="<reason>"` on a subtree whose tab order follows a drawing (a track diagram, path by path) skips the reading-order check inside it; the reason must not be empty.
- **Components.** If a button, a tab, or another part should look the same
  everywhere, put `data-component="<type>"` on every copy of it. The types
  include `nav-item`, `nav-subitem` (a view nested under a job in a side
  column), `nav-group-heading`, `tab` (a tab in a tab strip), `primary-button`,
  and so on. The tool compares all the parts of one type in a run. Their fonts,
  colors, and border styles must match. The sizes of their text, borders,
  corners, and padding may differ by 2px. The tool compares two parts only if
  they have the same look, theme, screen size, state, and surface. The state is
  selected, disabled, or neither. To find the surface of a part, the tool looks
  for `data-surface` on the part itself and then on each element around the
  part. The tool uses the first value it finds. If a page has no `data-surface`,
  the whole page counts as one surface. Run all pages in one command to compare
  them. The Realistic look draws some controls as real objects, such as a paper
  slip, a stamp, or a lever. Leave `data-component` off those, because each has
  its own design.
- **Navigation.** Groups of navigation are `nav`, `role=navigation`, `role=tablist`, or `data-nav`; a destination (href, `data-view`, or `data-nav-target`) may show in only one at a time. `data-nav-level="job"` or `"view"` on a group makes them different levels: a job link and its first view may share an address across levels, but not within one. `data-nav-ok` exempts a group.
- **Skip link.** The first control on a page, inside its `header`, is a link to the `id` of its `main` element, unless the
  page has no controls before `main`. To hide the link until it has focus, use `opacity: 0` and
  `pointer-events: none`. A link moved off the side of the screen is reported by `edge`.
- **New tabs.** A link with `target="_blank"` needs a warning inside it that a new tab will open. Put
  `data-new-tab` on the warning, which is either words or a picture with an `aria-label` or `alt`.
- **Titles.** Each view sets a page title of its own. An address with no `#` opens the home
  view (`--home-view`), so the two may share a title.
- **Home.** `data-home` on the control that takes a person to the home view
  (`#home`, or `--home-view`). Every other view must show it without scrolling.
- **Top bar.** `data-topbar` on the top bar (`data-chrome` on other app chrome).
- **Lists and cards.** `data-list` on a paginated list or table. `data-card` on
  a card; with one control, a click near its corner must do what the control
  does. `data-log` on a log list.
- **Modules.** `data-module="<name>"` on the elements a module adds; switched
  off by a JSON array of names in `dr-modules-off` (`--modules-off-key`).
- **Themes.** The theme setting (`dr-shell-theme`, `dr-theme`; `--theme-keys`) accepts `light`, `dark`, `auto`, and `contrast`; the tool also asks the browser for `prefers-contrast: more` and, in its own pass, `forced-colors: active`. In the contrast theme `[contrast]` uses the WCAG AAA limits (7:1, large text 4.5:1).
- **Color states.** `data-state="<name>"` on lamps, signal aspects, and marks for occupied and clear track that differ by color; two with different names but the same words must still differ in lightness under protanopia, deuteranopia, tritanopia, and achromatopsia.
- **Units.** `dr-units` (`--units-key`) holds `in` or `cm`.
- **Settings.** `data-setting="<storage key>=<value>"` on each control in the
  person menu that sets look, theme, units, or language. When a person
  clicks the control, the page saves the value. Until then, the page saves
  nothing. The value must survive a view change and a reload. If a person picks
  another look or theme, the page must show the new colors and fonts right away.
- **Reading settings.** The controls whose `data-setting` key is a reading key
  (`dr-text`, `dr-font`, and `dr-spacing`; `--reading-keys`) are the text size,
  font, and spacing a person picks. Every combination of their values is tried on
  every view at 320, 390, and 1280 pixels, so list the values from the smallest to the largest:
  `--quick` takes the first and the last, and opened states are checked at the last.
- **Surfaces.** `data-surface` on paper, panels, tags, sheets, and bars. Once a
  page declares any, controls and text must sit on one (or on app chrome).
  `data-stamp` on an ink impression, which must lie fully inside its surface.
- **Names and values.** Wherever a page shows the name of a car, a train, or
  anything else, add `data-entity="<type>:<id>"`. The tool reads the name from
  `data-name` or from the element's text, and reports an ID with two names. Mark
  each value with `data-value="<type>"`. The types are road-number, box-code,
  place, time, and date. Within a look, every value of one type must have the
  same style. `data-status` on a status, which needs words.
- **Truncation.** `data-truncate-ok` where an ellipsis is allowed; the full
  text must then be in `title` or `aria-label`.
- **Backgrounds.** `data-bg="<css color>"` on an element whose background is
  an image or gradient: the solid color that hover contrast and `affordance` judge against.
- **Mockups.** `data-mockup` once on a page that is a mockup, which allows the
  phrase "not in this mockup".
- **Exemptions.** `data-check-skip` on a control the click check must not press;
  `data-live` on what changes by itself (a clock); `data-jmri-ok` where [JMRI](https://www.jmri.org/)
  may be named; `data-copy-ok` to skip the wording check on an element;
  `data-real-date` on a real (not model) date; `data-tap-ok`
  on a group of controls that may touch; `data-display` on a full-screen
  display, which has no navigation and no Home link (so `home` skips it).
