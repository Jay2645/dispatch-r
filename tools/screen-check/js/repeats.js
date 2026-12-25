// The same thing said or drawn twice, and odd ones out.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // [repeat]: finds text that shows twice in one row or card. It also finds
  // repeated log entries.
  repeatProblems() {
    const out = [];
    for (const row of this.showing('tr, li, [data-card]')) {
      const seen = new Set();
      // an open picker shows the chosen value, and that value is among its options: not a repeat
      const shown = new Set(
        [...row.querySelectorAll('[aria-haspopup], [aria-expanded]')].map((x) => this.text(x, 80).toLowerCase()),
      );
      for (const e of row.querySelectorAll('*')) {
        if (!this.visible(e) || e.closest('svg, [aria-hidden="true"]')) continue;
        const t = this.ownText(e).toLowerCase();
        if (!t || !(/\s/.test(t) || /\d{2,}/.test(t))) continue;
        if (shown.has(t) && e.closest('[role=listbox], [role=menu], [role=option], [role=menuitem]')) continue;
        if (seen.has(t))
          out.push([
            'repeat',
            'the same text twice in one ' + row.tagName.toLowerCase() + ': "' + t.slice(0, 40) + '"',
          ]);
        seen.add(t);
      }
    }
    out.push(...this.codeRepeatedNearbyProblems());
    for (const log of document.querySelectorAll('[data-log]')) {
      const items = [...log.children].filter((x) => this.visible(x)).map((x) => this.text(x, 200));
      for (let i = 1; i < items.length; i++)
        if (items[i] && items[i] === items[i - 1])
          out.push(['repeat', 'the same log entry twice in a row: "' + items[i].slice(0, 40) + '"']);
    }
    return out;
  },

  // [repeat]: a code (data-value, such as a box code on a label tape) whose text is
  // said again in the words next to it in the same row or card ("A1" beside "Box A1").
  codeRepeatedNearbyProblems() {
    const out = [];
    for (const row of this.showing('tr, li, [data-card]')) {
      const codes = [...row.querySelectorAll('[data-value]')].filter(
        (c) => this.visible(c) && this.text(c, 20).length <= 12,
      );
      for (const code of codes) {
        const t = this.text(code, 12);
        const word = new RegExp(
          '(^|[^A-Za-z0-9])' + t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '([^A-Za-z0-9]|$)',
          'i',
        );
        const near = this.textElements().filter(
          (e) => row.contains(e) && !code.contains(e) && !e.contains(code) && word.test(this.ownText(e)),
        );
        if (near.length)
          out.push([
            'repeat',
            'code "' + t + '" is said again beside it: "' + this.ownText(near[0]).slice(0, 40) + '"',
          ]);
      }
    }
    return out;
  },

  // [size-outlier]: a card that is much taller or shorter than the median card
  // in its row.
  sizeOutlierProblems() {
    const out = [],
      byParent = new Map();
    for (const c of this.showing('[data-card], .tiles > *')) {
      const r = c.getBoundingClientRect();
      if (!byParent.has(c.parentElement)) byParent.set(c.parentElement, []);
      byParent.get(c.parentElement).push({ c, top: Math.round(r.top / 8), h: r.height });
    }
    for (const cards of byParent.values()) {
      const rows = new Map();
      for (const x of cards) {
        if (!rows.has(x.top)) rows.set(x.top, []);
        rows.get(x.top).push(x);
      }
      for (const row of rows.values()) {
        if (row.length < 3) continue;
        const heights = row.map((x) => x.h).sort((a, b) => a - b),
          middle = heights[Math.floor(heights.length / 2)];
        for (const x of row)
          if (Math.abs(x.h - middle) > middle * 0.4)
            out.push([
              'size-outlier',
              Math.round(x.h) +
                'px tall in a row where the middle card is ' +
                Math.round(middle) +
                'px: ' +
                this.label(x.c),
            ]);
      }
    }
    return out;
  },

  // [status-words]: a status must have words.
  statusWordProblems() {
    return this.showing('[data-status]')
      .filter((e) => !/[\p{L}\p{N}]/u.test(this.visibleWords(e)))
      .map((e) => ['status-words', 'status shows no words: ' + this.name(e)]);
  },
});
