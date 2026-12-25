// Lists a check reads: wording rules, retired phrases, date patterns. Add a line to extend one.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Wording rules for the [copy] check. Each rule has a pattern to look for and
  // the message to report. Add a line here to forbid more.
  COPY_RULES: [
    [/\d\s+of\s+\d/, 'shows "of <number>" after a value'],
    [/\bis normal\b/i, 'reassures that a state is normal'],
    [/\bThis version\b/, 'explains the version of the screen'],
    [/\(stands on/i, 'explains how the screen works'],
    [/\bRead-only\.\s+\S/, 'explains how the screen works'],
  ],

  // Phrases that must not show, for the [retired-words] check. An entry has a
  // pattern, a name for the phrase, and a selector for the places where the
  // phrase is allowed. Add a line to ban more.
  RETIRED: [
    [/\bJMRI\b/, 'JMRI named', '[data-jmri-ok]'],
    [/\bFind a box\b/i, 'retired wording "Find a box"'],
    [/\bLabel a box\b/i, 'retired wording "Label a box"'],
    [/\bTower operator\b/i, 'retired wording "Tower operator"'],
    [/\bnot in this mockup\b/i, '"not in this mockup" outside a page marked data-mockup', '[data-mockup]', true],
  ],

  // The menus, listboxes, sheets, and dialogs that open over the page.
  POPUP: '.menu, [role=menu], [role=listbox], [role=dialog]',
  // Widths from here up are desktop; the pinned emergency stop strip may be this tall at most.
  WIDE: 1000,
  ESTOP_STRIP_MAX: 96,
  // A part may be this far (px) from the object it belongs to and still count as touching.
  ATTACHED_GAP: 2,
  // How far (px) past each line of text to measure the background. Keep this at
  // 0. With a larger number, the check would pick up the borders of nearby
  // boxes.
  PIXEL_MARGIN: 0,
  // How far (px) a baseline may be from a rule on a ruled surface.
  RULED_TOLERANCE: 3,
  // Pixels kept clear inside an element's border when looking at the background behind its text.
  PIXEL_EDGE: 1,
  // How far (px) the text of sibling controls may start from the left of each.
  ALIGN_TOLERANCE: 2,
  // Most options of one filter that are tried.
  FILTER_OPTIONS_MAX: 20,
  // Each entry is [N, factor]. If a text has up to N characters, its
  // translation can be `factor` times as long. Short labels grow the most
  // ("Save" becomes "Speichern"), and running text grows by about a third. The
  // long-language pass uses these factors. Each factor is the top of the range
  // for that length in W3C's "Text size in translation"
  // (https://www.w3.org/International/articles/article-text-size).
  TRANSLATION_GROWTH: [
    [10, 3],
    [20, 2],
    [30, 1.8],
    [50, 1.6],
    [70, 1.7],
    [Infinity, 1.3],
  ],
  // Windows this wide or narrower count as a phone for the content-first check.
  PHONE_WIDTH: 480,
  // The emergency stop is a bar pinned to the bottom of the window: its bottom edge is at most this far above it.
  ESTOP_BOTTOM_GAP: 24,
  // A box with a background image counts as a picture only if its text has this
  // many characters or fewer.
  PICTURE_TEXT_MAX: 40,
  // A state indicator can be up to this wide and this high (px). The check for
  // replayed animations ignores elements of this size or smaller.
  INDICATOR_MAX: 64,
  REPLAY_VIEW_SHARE: 0.5, // replayed animations over this share of the window count as the whole view
  // List rows and cards. The [copy] check reports parentheses in the text of a
  // row or a card.
  ROW_SELECTOR: 'li, tr, [data-card], [role=listitem], [role=row]',
  // Option and picker labels. The [copy] check reports parentheses in these
  // labels.
  OPTION_SELECTOR:
    'option, [role=option], [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox], [role=radio], [role=tab]',

  MONTHS:
    /\b(Jan(?:uary)?|Feb(?:ruary)?|Mar(?:ch)?|Apr(?:il)?|May|June?|July?|Aug(?:ust)?|Sep(?:t(?:ember)?)?|Oct(?:ober)?|Nov(?:ember)?|Dec(?:ember)?)\.? \d{1,2},? \d{4}\b/i,

  WEEKDAYS:
    /\b(Mon(?:day)?|Tue(?:s(?:day)?)?|Wed(?:nesday)?|Thu(?:r(?:s(?:day)?)?)?|Fri(?:day)?|Sat(?:urday)?|Sun(?:day)?)\b/i,
});
