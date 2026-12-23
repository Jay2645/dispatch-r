// The main scan, which runs the per-screen checks, and the checks made on text and layout.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Runs every check on one screen state. `phone` is true for a phone-sized
  // window. Returns {problems: [[check, text], ...]}. A second tool, axe-core
  // (https://github.com/dequelabs/axe-core), checks contrast, names, landmarks,
  // language, and image text.
  scan(phone, first = true) {
    const text = this.textProblems(phone);
    const found = [].concat(
      this.sidewaysProblems(),
      this.nativeSelectProblems(),
      text,
      this.boxEdgeProblems(),
      this.controlProblems(),
      this.topbarProblems(phone),
      this.longListProblems(),
      this.overlapProblems(),
      this.extra(phone, first),
    );
    const seen = new Set();
    const problems = found.filter((p) => {
      const k = p.join('|');
      return seen.has(k) ? false : (seen.add(k), true);
    });
    return { problems };
  },

  // The structure, naming, and look checks that need no click or scroll.
  // first: the screen as loaded; checks of a filter's default value are made only then, not after clicks chose values.
  extra(phone, first) {
    return [].concat(
      this.surfaceProblems(),
      this.stampProblems(),
      this.attachedProblems(),
      this.ruledAlignProblems(),
      this.repeatProblems(),
      this.sizeOutlierProblems(),
      this.statusWordProblems(),
      this.tapSpacingProblems(),
      this.affordanceProblems(phone),
      this.alignConsistentProblems(),
      this.sameJobProblems(),
      this.duplicateActionProblems(),
      this.contentFirstProblems(phone),
      this.rawLinkProblems(),
      this.autofocusProblems(),
      this.tooltipOnlyProblems(),
      this.newTabProblems(),
      this.textOutsideBoxProblems(),
      this.textOverPictureProblems(),
      this.partOverTextProblems(),
      this.fieldHintProblems(),
      this.estopAboveNavProblems(),
      this.scrollCueProblems(phone),
      first ? this.filterDefaultProblems() : [],
      this.drawnTextClippedProblems(),
      this.brokenWordProblems(),
      this.narrowProblems(),
      this.decorationOverTextProblems(),
      this.emptySpaceProblems(),
    );
  },

  // The checks made on each piece of text.
  textProblems(phone) {
    const out = [];
    for (const e of this.textElements()) {
      const c = getComputedStyle(e);
      if (c.position === 'fixed' && e.closest('[aria-hidden="true"]')) continue;
      out.push(...this.cutOffProblems(e, c), ...this.edgeProblems(e), ...this.minTextProblems(e, c, phone));
      out.push(...this.copyProblems(e), ...this.weekdayProblems(e));
    }
    return out;
  },

  sidewaysProblems() {
    const vw = document.documentElement.clientWidth;
    return document.documentElement.scrollWidth > vw + 1
      ? [['sideways', 'page scrolls sideways ' + document.documentElement.scrollWidth + '>' + vw]]
      : [];
  },

  nativeSelectProblems() {
    return [...document.querySelectorAll('select, option')].map((e) => [
      'native-select',
      'native ' + e.tagName.toLowerCase() + ' ' + this.name(e),
    ]);
  },

  // [clipped] and [truncate]: text cut off by its own box or by a frame, or
  // [table-scroll] for a scroll area that needs sideways scrolling on a wide screen.
  cutOffProblems(e, c) {
    const out = [],
      vw = document.documentElement.clientWidth,
      r = e.getBoundingClientRect(),
      txt = this.text(e, 40);
    if (e.scrollWidth > e.clientWidth + 1 && !/^(auto|scroll|visible)$/.test(c.overflowX)) {
      if (c.textOverflow !== 'ellipsis')
        out.push(['clipped', 'text cut off by its own box: ' + this.name(e) + ' "' + txt + '"']);
      else if (!e.closest('[data-truncate-ok]'))
        out.push([
          'truncate',
          'text cut with an ellipsis (mark data-truncate-ok if intended): ' + this.name(e) + ' "' + txt + '"',
        ]);
      else if (
        !(e.getAttribute('title') || e.getAttribute('aria-label') || '').includes(e.textContent.trim().slice(0, 20))
      )
        out.push([
          'truncate',
          'truncated text has no full text in title or aria-label: ' + this.name(e) + ' "' + txt + '"',
        ]);
    }
    for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
      const ac = getComputedStyle(a);
      if (ac.overflowX === 'auto' || ac.overflowX === 'scroll') {
        if (vw >= 768 && a.scrollWidth > a.clientWidth + 2 && a.tagName !== 'PRE')
          out.push(['table-scroll', 'needs sideways scroll on a wide screen: ' + this.name(a)]);
        break;
      }
      if (ac.overflowX === 'visible' && ac.overflowY === 'visible') continue;
      const ar = a.getBoundingClientRect();
      const sideways = ac.overflowX !== 'visible' && (r.right > ar.right + 2 || r.left < ar.left - 2);
      const vertical = ac.overflowY !== 'visible' && (r.bottom > ar.bottom + 2 || r.top < ar.top - 2);
      if (sideways || vertical) {
        out.push(['clipped', 'text clipped by ' + this.name(a) + ': ' + this.name(e) + ' "' + txt + '"']);
        break;
      }
    }
    return out;
  },

  // The scroll area (if any) that holds this element.
  scrollAreaOf(e) {
    for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
      const ox = getComputedStyle(a).overflowX;
      if (ox === 'auto' || ox === 'scroll') return a;
    }
    return null;
  },

  // [edge]: text past the window edge, or inside it by less than 8px.
  edgeProblems(e) {
    if (this.scrollAreaOf(e)) return [];
    const vw = document.documentElement.clientWidth,
      r = this.clippedRect(e),
      txt = this.text(e, 40);
    if (!r) return [];
    if (r.right > vw + 1 || r.left < -1) return [['edge', 'past the window edge: ' + this.name(e) + ' "' + txt + '"']];
    const range = document.createRange();
    let left = 1e9,
      right = -1e9;
    for (const n of e.childNodes) {
      if (n.nodeType !== 3 || !n.textContent.trim()) continue;
      range.selectNodeContents(n);
      const b = range.getBoundingClientRect();
      if (b.width) {
        left = Math.min(left, Math.max(b.left, r.left));
        right = Math.max(right, Math.min(b.right, r.right));
      }
    }
    return right > vw - 8 || left < 8
      ? [['edge', 'text within 8px of the window edge: ' + this.name(e) + ' "' + txt + '"']]
      : [];
  },

  // [min-text]
  minTextProblems(e, c, phone) {
    const size = parseFloat(c.fontSize);
    return phone && size < 14 - 0.01
      ? [['min-text', size + 'px text on a phone: ' + this.name(e) + ' "' + this.text(e, 40) + '"']]
      : [];
  },

  // [copy] and [retired-words]
  copyProblems(e) {
    if (e.closest('[data-copy-ok]')) return [];
    const out = [],
      t = this.ownText(e);
    for (const [re, why] of this.COPY_RULES)
      if (re.test(t)) out.push(['copy', why + ': ' + this.name(e) + ' "' + t.slice(0, 50) + '"']);
    for (const [re, why, allowedBy, pageWide] of this.RETIRED) {
      const allowed = allowedBy && (pageWide ? document.querySelector(allowedBy) : e.closest(allowedBy));
      if (re.test(t) && !allowed) out.push(['retired-words', why + ': ' + this.name(e) + ' "' + t.slice(0, 50) + '"']);
    }
    if (e.closest(this.OPTION_SELECTOR + ', ' + this.ROW_SELECTOR) && /[()]/.test(t))
      out.push(['copy', 'parentheses in a picker label or list row: ' + this.name(e) + ' "' + t.slice(0, 40) + '"']);
    return out;
  },

  // [weekday]: a date with no weekday in the element or the three levels above it.
  weekdayProblems(e) {
    const t = this.ownText(e);
    if (e.closest('[data-real-date]') || !this.MONTHS.test(t)) return [];
    let near =
      (e.textContent || '') +
      ' ' +
      (e.parentElement ? e.parentElement.textContent : '') +
      ' ' +
      (e.getAttribute('aria-label') || '');
    for (let x = e.parentElement, i = 0; x && i < 3; x = x.parentElement, i++)
      near += ' ' + (x.getAttribute('aria-label') || '');
    return this.WEEKDAYS.test(near) ? [] : [['weekday', 'date without a weekday: "' + t.slice(0, 40) + '"']];
  },

  // [edge]: boxes in the main area that end within 8px of the right edge.
  boxEdgeProblems() {
    const out = [],
      vw = document.documentElement.clientWidth,
      main = document.querySelector('main, [role=main]');
    if (!main) return out;
    for (const e of main.querySelectorAll('*')) {
      if ((e.closest('svg') && e.tagName.toLowerCase() !== 'svg') || !this.visible(e)) continue;
      const r = this.clippedRect(e);
      if (!r || r.right - r.left >= vw * 0.95 || r.right - r.left < 8 || getComputedStyle(e).position === 'fixed')
        continue;
      if (r.right > vw - 8 && r.right <= vw + 1)
        out.push(['edge', 'box within 8px of the window edge: ' + this.name(e)]);
    }
    return out;
  },

  // [touch-target] and [icon-only]
  controlProblems() {
    const out = [];
    const fields =
      'input[type=checkbox], input[type=radio], input[type=range], input[type=text], input[type=search], input[type=number], textarea, select, input:not([type])';
    for (const e of document.querySelectorAll(this.CONTROL_SELECTOR)) {
      if (!this.visible(e) || e.closest('[aria-hidden="true"]')) continue;
      const box =
        e.matches('input[type=checkbox], input[type=radio]') && e.labels && e.labels[0] && this.visible(e.labels[0])
          ? e.labels[0]
          : e;
      const r = box.getBoundingClientRect();
      const inlineLink = getComputedStyle(e).display === 'inline' && e.tagName === 'A';
      if (!inlineLink && (r.width < 43.5 || r.height < 43.5))
        out.push([
          'touch-target',
          Math.round(r.width) + 'x' + Math.round(r.height) + ' is under 44x44: ' + this.label(e),
        ]);
      const hasWords = /[\p{L}\p{N}]/u.test(this.visibleWords(e));
      if (!hasWords && !e.matches(fields) && !e.closest('[data-icon-ok]'))
        out.push([
          'icon-only',
          'control shows no words (add data-icon-ok, and an aria-label that axe checks, if an icon is right): ' +
            this.label(e),
        ]);
    }
    return out;
  },

  // [topbar]: the top bar may be taller when a person chooses larger text.
  topbarProblems(phone) {
    const bar = document.querySelector('[data-topbar]');
    if (!bar || !phone || !this.visible(bar)) return [];
    const h = bar.getBoundingClientRect().height,
      textSize = parseFloat(getComputedStyle(document.documentElement).fontSize),
      limit = 64 * Math.max(1, textSize / 16); // 16px is the default text size of a browser
    if (h <= limit + 0.5) return [];
    return [['topbar', 'top bar is ' + Math.round(h) + 'px tall on a phone (limit ' + Math.round(limit) + ')']];
  },

  // [long-list]
  longListProblems() {
    const out = [];
    for (const l of this.showing('[data-list]')) {
      const rows = (l.tagName === 'TABLE' ? [...l.querySelectorAll('tbody tr')] : [...l.children]).filter((x) =>
        this.visible(x),
      );
      if (rows.length > 25) out.push(['long-list', rows.length + ' rows showing at once (limit 25): ' + this.name(l)]);
    }
    return out;
  },

  // Text and controls worth comparing for [overlap], with their boxes.
  overlapCandidates() {
    return [
      ...document.body.querySelectorAll('button, a, input, select, h1, h2, h3, label, span, b, strong, p, td, th, li'),
    ]
      .filter((e) => {
        if (!this.visible(e)) return false;
        const own = this.ownText(e) || /^(BUTTON|A|INPUT|SELECT)$/.test(e.tagName);
        if (!own || e.closest('.menu, [role=dialog], [role=menu], [aria-hidden="true"]')) return false;
        for (let x = e.parentElement; x && x !== document.body; x = x.parentElement) {
          const cs = getComputedStyle(x);
          if (!/(auto|scroll)/.test(cs.overflowY + cs.overflowX)) continue;
          const ar = x.getBoundingClientRect(),
            r = e.getBoundingClientRect();
          if (r.bottom <= ar.top + 1 || r.top >= ar.bottom - 1 || r.right <= ar.left + 1 || r.left >= ar.right - 1)
            return false; // scrolled out of its own area
        }
        return true;
      })
      .map((e) => {
        const r = e.getBoundingClientRect();
        return { e, l: r.left, t: r.top, r: r.right, b: r.bottom, bar: this.barOf(e) };
      });
  },

  // [overlap]: items inside a bar are only compared with items in the same bar.
  overlapProblems() {
    const out = [],
      items = this.overlapCandidates();
    for (let i = 0; i < items.length; i++)
      for (let j = i + 1; j < items.length; j++) {
        const a = items[i],
          b = items[j];
        if (a.bar !== b.bar || a.e.contains(b.e) || b.e.contains(a.e)) continue;
        const across = Math.min(a.r, b.r) - Math.max(a.l, b.l),
          down = Math.min(a.b, b.b) - Math.max(a.t, b.t);
        if (across > 4 && down > 4) out.push(['overlap', this.label(a.e) + ' and ' + this.label(b.e)]);
      }
    return out;
  },
});
