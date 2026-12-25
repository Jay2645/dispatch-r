// [narrow]: text squeezed into a column so narrow that it reads one or two words per line.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // A block of several lines is hard to read if its lines have fewer characters
  // than this on average.
  NARROW_MIN_AVERAGE: 8,
  // A box that holds this many average characters or more is wide enough: short lines there come from long words.
  NARROW_WIDE_ENOUGH: 12,
  // On a 320px phone with the largest text, the widest spacing, and the
  // dyslexia font, even a full-width line holds only about ten characters. For
  // that reason, the check also compares the room for text in a box with a
  // full-width line. If a box has at least this share of that line, the box
  // counts as wide enough.
  NARROW_PAGE_SHARE: 0.7,
  // The page keeps this much room beside a full-width line (px).
  NARROW_PAGE_MARGIN: 32,

  // The nearest ancestor that lays the text out (not inline, not display: contents).
  textBlock(node) {
    for (let a = node.parentElement; a && a !== document.body; a = a.parentElement) {
      const d = getComputedStyle(a).display;
      if (d !== 'inline' && d !== 'contents') return a;
    }
    return document.body;
  },

  // The text nodes with words in them that a person can see, grouped by the block that lays them out.
  textByBlock() {
    const groups = new Map(),
      memo = new Map(),
      seen = new Map();
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const e = n.parentElement;
      if (!/\S/.test(n.data) || e.closest('svg, script, style, noscript, textarea, option')) continue;
      if (!seen.has(e)) seen.set(e, this.shown(e, memo));
      if (!seen.get(e)) continue;
      const block = this.textBlock(n);
      groups.set(block, (groups.get(block) || []).concat(n));
    }
    return groups;
  },

  // Each word of the text nodes with the rectangles it is drawn in (one per line it touches).
  wordRects(nodes) {
    const range = document.createRange(),
      words = [];
    for (const node of nodes) {
      for (const m of node.data.matchAll(/\S+/g)) {
        range.setStart(node, m.index);
        range.setEnd(node, m.index + m[0].length);
        const rects = [...range.getClientRects()].filter((r) => r.width > 0.5 && r.height > 0.5);
        if (rects.length) words.push({ length: m[0].length, rects, width: rects.reduce((sum, r) => sum + r.width, 0) });
      }
    }
    return words;
  },

  // Counts the lines that the words are drawn on. Words share a line if the
  // middle of one is between the top and the bottom of the other.
  lineCount(words) {
    const lines = [];
    for (const r of words.map((w) => w.rects[0])) {
      const middle = (r.top + r.bottom) / 2;
      const line = lines.find((l) => middle >= l.top - 1 && middle <= l.bottom + 1);
      if (line) {
        line.top = Math.min(line.top, r.top);
        line.bottom = Math.max(line.bottom, r.bottom);
      } else {
        lines.push({ top: r.top, bottom: r.bottom });
      }
    }
    return lines.length;
  },

  narrowProblems() {
    const out = [],
      pageWidth = document.documentElement.clientWidth - this.NARROW_PAGE_MARGIN;
    for (const [block, nodes] of this.textByBlock()) {
      const style = getComputedStyle(block);
      const room = block.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
      const words = this.wordRects(nodes);
      if (!(room > 0) || !words.length) continue;
      const lines = this.lineCount(words),
        characters = words.reduce((sum, w) => sum + w.length, 0);
      const average = (characters + words.length - lines) / lines; // the space between two words counts
      const charWidth = words.reduce((sum, w) => sum + w.width, 0) / characters;
      const holds = room / charWidth;
      const bar = Math.min(this.NARROW_WIDE_ENOUGH, this.NARROW_PAGE_SHARE * (pageWidth / charWidth));
      // A heading of one or two words can take two lines in a small box.
      const heading = words.length <= 2 && holds >= Math.min(this.NARROW_MIN_AVERAGE, bar);
      if (lines < 2 || average >= this.NARROW_MIN_AVERAGE || holds >= bar || heading) continue;
      out.push([
        'narrow',
        'text squeezed into a column so narrow that it reads a word or two per line: ' + this.label(block),
      ]);
    }
    return out;
  },
});
