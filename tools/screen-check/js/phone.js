// Checks for phones and for drawings. They cover bottom bars, sideways
// scrolling, filters, cut-off words, broken words, and decorations over text.
//
// This file is one JavaScript object literal. screencheck/session.py joins all
// the files in this folder into one object, so methods call each other with
// `this`.
({
  // A bar along the bottom of the window: wide, not tall, and in the lower half. A side column that
  // is pinned (sticky) is not one.
  isBottomBar(bar) {
    const r = bar.getBoundingClientRect();
    return this.barSide(bar) === 'bottom' && r.width >= window.innerWidth * 0.8 && r.height <= window.innerHeight * 0.3;
  },

  // [estop]: with the job bar (data-nav-level) pinned to the bottom of the window, the bar must
  // touch the bottom edge and the emergency stop must sit directly above it, never below it.
  estopAboveNavProblems() {
    const bar = this.showing('[data-nav-level]')
      .map((g) => this.barOf(g))
      .find((b) => b && this.isBottomBar(b));
    const stop = this.showing('[data-estop]')[0];
    if (!bar || !stop) return [];
    const out = [],
      b = bar.getBoundingClientRect(),
      s = stop.getBoundingClientRect();
    if (Math.abs(window.innerHeight - b.bottom) > 1)
      out.push([
        'estop',
        'the bottom job bar does not touch the bottom edge of the window (' +
          Math.round(window.innerHeight - b.bottom) +
          'px above it)',
      ]);
    // How far above the bar it sits is judged by estop(), with every other rule for the stop.
    if (s.top >= b.top - 1)
      out.push(['estop', 'the emergency stop is below or inside the bottom job bar, not above it']);
    return out;
  },

  // [scroll-cue]: on a phone, something that scrolls sideways needs a visible cue inside or beside
  // it (a fade or a chevron marked data-scroll-cue), unless data-scroll-ok="<reason>".
  scrollCueProblems(phone) {
    if (!phone) return [];
    const out = [];
    for (const e of document.querySelectorAll('*')) {
      const c = getComputedStyle(e);
      if (!/^(auto|scroll)$/.test(c.overflowX) || e.scrollWidth <= e.clientWidth + 1 || !this.visible(e)) continue;
      if (e.closest('[data-scroll-ok]:not([data-scroll-ok=""])')) continue;
      const cue = [
        ...e.querySelectorAll('[data-scroll-cue]'),
        ...(e.parentElement ? e.parentElement.querySelectorAll(':scope > [data-scroll-cue]') : []),
      ];
      if (!cue.some((x) => this.visible(x)))
        out.push(['scroll-cue', 'scrolls sideways with nothing showing that it does: ' + this.name(e)]);
    }
    return out;
  },

  // The value a filter (data-filter) is set to, as text; null if it cannot be read.
  filterValue(e) {
    if (e.tagName === 'SELECT')
      return e.options[e.selectedIndex] ? e.options[e.selectedIndex].textContent.trim() || e.value : '';
    if (e.hasAttribute('data-filter-value')) return e.getAttribute('data-filter-value');
    const on = e.querySelector('[aria-selected="true"], [aria-checked="true"], [aria-pressed="true"]');
    return on ? this.text(on, 40) : null;
  },

  // [filter-default]: a filter starts at "All" (or empty). If it starts at another choice,
  // data-default-reason explains that choice.
  filterDefaultProblems() {
    const out = [];
    for (const e of this.showing('[data-filter]')) {
      if ((e.getAttribute('data-default-reason') || '').trim()) continue;
      const v = this.filterValue(e);
      if (v !== null && !/^(all|any)\b|^$/i.test(v.trim()))
        out.push(['filter-default', this.name(e) + ' starts at "' + v + '", not All']);
    }
    return out;
  },

  // [clipped]: drawn text cut by the edge of its drawing or container. A container that scrolls
  // sideways is left to [scroll-cue].
  drawnTextClippedProblems() {
    const out = [];
    for (const t of this.showing('svg text, svg tspan')) {
      const r = t.getBoundingClientRect();
      for (let a = t.parentElement; a && a !== document.body; a = a.parentElement) {
        const c = getComputedStyle(a);
        if (c.overflowX === 'visible' && c.overflowY === 'visible') continue;
        if (/^(auto|scroll)$/.test(c.overflowX)) break;
        const ar = a.getBoundingClientRect();
        if (r.left < ar.left - 1 || r.right > ar.right + 1 || r.top < ar.top - 1 || r.bottom > ar.bottom + 1) {
          out.push(['clipped', 'drawn text cut by the edge of ' + this.name(a) + ': ' + this.label(t)]);
          break;
        }
      }
    }
    return out;
  },

  // [broken-word]: finds a word that is split across two lines. Hyphenated words and text marked data-break-ok are allowed to split. Numbers joined by hyphens, such as 4-8-4, have to stay on one line.
  brokenWordProblems() {
    const out = [],
      range = document.createRange();
    for (const e of this.textElements()) {
      if (e.closest('[data-break-ok]')) continue;
      for (const n of [...e.childNodes].filter((x) => x.nodeType === 3)) {
        for (const m of n.textContent.matchAll(/\S+/g)) {
          if (/[-\u00ad\u2010\u2011]/.test(m[0]) && !/^[0-9]+(-[0-9]+)+$/.test(m[0])) continue; // 4-8-4 is one word
          range.setStart(n, m.index);
          range.setEnd(n, m.index + m[0].length);
          // Firefox (https://www.firefox.com/) gives an invisible character an empty box. The check looks at the visible
          // letters and skips the empty boxes.
          const rects = [...range.getClientRects()].filter((r) => r.width > 0);
          const tops = rects.map((r) => r.top);
          if (rects.length > 1 && Math.max(...tops) - Math.min(...tops) > rects[0].height * 0.5)
            out.push(['broken-word', '"' + m[0] + '" is split over two lines: ' + this.name(e)]);
        }
      }
    }
    return out;
  },

  // Finds the box of a ::before or ::after pseudo-element. The pseudo-element
  // must have content and use `position: absolute`. If not, the function
  // returns null.
  pseudoBox(host, which) {
    const c = getComputedStyle(host, which);
    if (!c.content || c.content === 'none' || c.content === 'normal' || c.position !== 'absolute') return null;
    const h = host.getBoundingClientRect(),
      px = (v) => (v === 'auto' ? null : parseFloat(v));
    const w = px(c.width),
      ht = px(c.height);
    if (!w || !ht) return null;
    const left = px(c.left) !== null ? h.left + px(c.left) : px(c.right) !== null ? h.right - px(c.right) - w : h.left,
      top = px(c.top) !== null ? h.top + px(c.top) : px(c.bottom) !== null ? h.bottom - px(c.bottom) - ht : h.top;
    return { left, top, right: left + w, bottom: top + ht, z: c.zIndex };
  },

  // [decoration-over-text]: a decoration that paints over text in the same
  // card. A decoration is one of these:
  // - an element with no text that is aria-hidden or marked data-decoration
  // - a ::before or ::after with content
  // If a ::before has no positive z-index, it lies behind the text of its own
  // element. If a decoration has a negative z-index, it lies behind the text
  // too. An open menu or listbox is meant to lie over the page, so the check
  // skips the popup and everything in it.
  decorationOverTextProblems() {
    const out = [];
    for (const card of this.showing('[data-card], li, tr, article, section')) {
      if (card.closest(this.POPUP)) continue;
      const decorations = [];
      for (const d of card.querySelectorAll('[aria-hidden="true"], [data-decoration]')) {
        if (d.textContent.trim() || d.closest('svg') || !this.visible(d) || getComputedStyle(d).position === 'static')
          continue;
        if (d.closest(this.POPUP)) continue;
        decorations.push({
          box: d.getBoundingClientRect(),
          name: this.name(d),
          z: getComputedStyle(d).zIndex,
          type: 'element',
          el: d,
        });
      }
      for (const host of [card, ...card.querySelectorAll('*')]) {
        if (host.closest(this.POPUP)) continue;
        for (const which of ['::before', '::after']) {
          const box = this.pseudoBox(host, which);
          if (box) decorations.push({ box, name: this.name(host) + which, z: box.z, type: which, el: host });
        }
      }
      for (const d of decorations) {
        if (d.z !== 'auto' && parseInt(d.z, 10) < 0) continue;
        const over = this.textElements().find(
          (t) => card.contains(t) && !t.closest(this.POPUP) && this.paintsOver(d, t) && this.overlaps(d.box, t),
        );
        if (over) out.push(['decoration-over-text', d.name + ' paints over the text ' + this.label(over)]);
      }
    }
    return out;
  },

  // Returns true if the browser paints a decoration on top of a text. The
  // function uses the first of these rules that fits:
  // 1. If the decoration has a positive z-index, the result is true.
  // 2. If the decoration is a ::after, the result is true.
  // 3. If the decoration is the ::before of an element that holds the text, the
  //    result is false.
  // 4. If the text comes before the decoration in the HTML, the result is true.
  // 5. If the text comes after the decoration in the HTML, the result is false.
  paintsOver(d, t) {
    if (d.z !== 'auto' && parseInt(d.z, 10) > 0) return true;
    const before = !!(t.compareDocumentPosition(d.el) & Node.DOCUMENT_POSITION_FOLLOWING);
    if (d.type === '::after') return true;
    if (d.type === '::before') return before && !d.el.contains(t);
    return before;
  },

  // True if a box overlaps the lines of text of an element by more than a couple of pixels.
  overlaps(box, textElement) {
    const range = document.createRange(),
      rects = [];
    for (const n of [...textElement.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
      range.selectNodeContents(n);
      rects.push(...range.getClientRects());
    }
    return rects.some(
      (r) =>
        Math.min(r.right, box.right) - Math.max(r.left, box.left) > 2 &&
        Math.min(r.bottom, box.bottom) - Math.max(r.top, box.top) > 2,
    );
  },

  // The filters (data-filter, not data-filter-new) and the options of each: [{index, options: [value]}].
  filterOptions() {
    return this.showing('[data-filter]:not([data-filter-new])').map((e, index) => ({
      index,
      options:
        e.tagName === 'SELECT'
          ? [...e.options].slice(0, this.FILTER_OPTIONS_MAX).map((o) => o.value)
          : [...e.querySelectorAll('[data-filter-option]')].slice(0, this.FILTER_OPTIONS_MAX).map((o, k) => String(k)),
    }));
  },

  // Chooses one option of a filter; returns the middle of a picker option to click, or null for a select.
  chooseFilterOption(index, value) {
    const e = this.showing('[data-filter]:not([data-filter-new])')[index];
    if (e.tagName === 'SELECT') {
      e.value = value;
      e.dispatchEvent(new Event('input', { bubbles: true }));
      e.dispatchEvent(new Event('change', { bubbles: true }));
      return null;
    }
    const option = [...e.querySelectorAll('[data-filter-option]')][Number(value)];
    option.scrollIntoView({ block: 'center' });
    const r = option.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  },

  // A page marks its result count with data-result-count, or its list of results with data-results.
  // Returns true if there are no results and false if there are some. Returns
  // null if the page has neither mark.
  resultsEmpty() {
    const count = this.showing('[data-result-count]')[0];
    if (count) return parseInt(count.textContent.replace(/[^0-9]/g, '') || '0', 10) === 0;
    const list = this.showing('[data-results]')[0];
    return list ? [...list.children].filter((x) => this.visible(x)).length === 0 : null;
  },
});
