// Text over pictures: finding what to measure, hiding text, and where to sample.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // The element's box cut down to what its scroll and clip areas show (the window
  // is not counted), or null if none of it shows.
  clippedRect(e) {
    const r = e.getBoundingClientRect();
    let part = { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
      const c = getComputedStyle(a);
      if (c.overflowX === 'visible' && c.overflowY === 'visible') continue;
      // Leave out the borders of a scroll area. The browser never draws the
      // content over them.
      const ar = a.getBoundingClientRect();
      part = {
        left: Math.max(part.left, ar.left + parseFloat(c.borderLeftWidth)),
        top: Math.max(part.top, ar.top + parseFloat(c.borderTopWidth)),
        right: Math.min(part.right, ar.right - parseFloat(c.borderRightWidth)),
        bottom: Math.min(part.bottom, ar.bottom - parseFloat(c.borderBottomWidth)),
      };
    }
    return part.right > part.left && part.bottom > part.top ? part : null;
  },

  // The part of an element that can be seen: inside the window and inside every
  // scroll or clip area around it. null if none of it can be seen.
  visiblePart(e) {
    const clipped = this.clippedRect(e);
    if (!clipped) return null;
    const part = {
      left: Math.max(clipped.left, 0),
      top: Math.max(clipped.top, 0),
      right: Math.min(clipped.right, window.innerWidth),
      bottom: Math.min(clipped.bottom, window.innerHeight),
    };
    return part.right - part.left > 1 && part.bottom - part.top > 1 ? part : null;
  },

  // Text with an image or gradient behind it, which axe cannot judge, plus the
  // elements axe listed as unjudged (selectors), that are showing in the window.
  // Returns {candidates: [{color, large, label, rects}], unmeasurable: [label], outOfSight: [label], covered: [label]}, where rects are
  // the places to look at the background (see sampleRects). Text anywhere on the page is
  // included, below the fold too.
  pixelCandidates(unjudged) {
    const chosen = new Set(), // each element is measured: the same words can sit on two backgrounds
      fields = [],
      unmeasurable = [],
      outOfSight = [],
      covered = [];
    const known = window.__scKnown || new Set();
    const add = (e) => chosen.add(e);
    for (const e of this.textElements()) if (!e.closest('[data-bg]') && !this.background(e)) add(e);
    for (const selector of unjudged) {
      const e = document.querySelector(selector);
      if (!e) continue;
      if (this.ownText(e)) add(e);
      else if (e.matches(this.TEXT_FIELD)) fields.push(e);
      else unmeasurable.push(this.label(e));
    }
    const candidates = fields.map((e) => this.fieldCandidate(e)).filter(Boolean);
    for (const e of chosen.values()) {
      if (!this.painted(e)) continue;
      if (!this.clippedRect(e)) {
        outOfSight.push(this.label(e)); // scrolled away inside its own box: the tool cannot see it
        continue;
      }
      // Only text in the window can be checked for something drawn over it; the rest is
      // taken as it lies (nothing here scrolls the page or any scroll area).
      if (this.inWindow(e.getBoundingClientRect()) && this.coveredByOther(e)) {
        if (!known.has(e)) covered.push(this.label(e)); // the tool cannot see the background of covered text
        continue;
      }
      candidates.push(this.pixelCandidate(e));
    }
    return { candidates, unmeasurable, outOfSight, covered };
  },

  // Saves a list of the text on the page before the tool clicks something. The click can open a menu on top of that
  // text. pixelCandidates checks the list after the click. If the menu now covers some of that text, pixelCandidates
  // skips the covered text. Nobody can read text under a menu.
  rememberTexts() {
    const texts = [...this.textElements(), ...document.querySelectorAll('svg text, svg tspan, svg textPath')];
    const memo = new Map();
    window.__scKnown = new Set(texts.filter((e) => this.shown(e, memo)));
  },

  // What is measured for one text: its paint color (read now, before any hiding style is
  // applied; text fill can differ from color), whether it is large, where to look at the
  // background (page coordinates, or window coordinates for a fixed or sticky bar, which a
  // full-page picture cannot show in place) and, for drawn text, its contrast with its shape.
  pixelCandidate(e) {
    const c = getComputedStyle(e),
      size = parseFloat(c.fontSize),
      ink = this.rgba(this.paintColor(e, c)),
      pinned = !!this.barOf(e);
    const dx = pinned ? 0 : window.scrollX,
      dy = pinned ? 0 : window.scrollY;
    return {
      color: ink,
      ratio: e.ownerSVGElement && this.inWindow(e.getBoundingClientRect()) ? this.drawnTextRatio(e, ink) : null,
      large: size >= 24 || (size >= 18.66 && +c.fontWeight >= 700),
      label: this.label(e),
      pinned,
      rects: this.sampleRects(e).map(([x, y, w, h]) => [x + dx, y + dy, w, h]),
    };
  },

  // A field's words are its value, or its placeholder while it is empty, drawn inside its padding.
  TEXT_FIELD:
    'textarea, input:not([type]), input[type=text], input[type=search], input[type=email], input[type=number], input[type=tel], input[type=url], input[type=password]',

  // What is measured for the words in a text field (see pixelCandidate). Null for an empty field with no
  // placeholder, or words painted fully transparent: there is nothing to read.
  fieldCandidate(e) {
    if (!e.value && !e.placeholder) return null;
    const c = getComputedStyle(e),
      words = e.value ? c : getComputedStyle(e, '::placeholder'),
      ink = this.rgba(this.paintColor(e, words)),
      clip = this.clippedRect(e);
    if (ink[3] === 0 || !clip) return null;
    const pinned = !!this.barOf(e),
      dx = pinned ? 0 : window.scrollX,
      dy = pinned ? 0 : window.scrollY,
      box = e.getBoundingClientRect(),
      inset = (side) => (parseFloat(c['border' + side + 'Width']) || 0) + (parseFloat(c['padding' + side]) || 0);
    const left = Math.max(clip.left, box.left + inset('Left')),
      top = Math.max(clip.top, box.top + inset('Top')),
      right = Math.min(clip.right, box.right - inset('Right')),
      bottom = Math.min(clip.bottom, box.bottom - inset('Bottom'));
    if (right <= left || bottom <= top) return null;
    const size = parseFloat(words.fontSize);
    return {
      color: ink,
      ratio: null,
      large: size >= 24 || (size >= 18.66 && +words.fontWeight >= 700),
      label: this.label(e) + (e.value ? '' : ' (its placeholder)'),
      pinned,
      rects: [[left + dx, top + dy, right - left, bottom - top]],
    };
  },

  // [field-edge]: the border or the fill of an empty text field must have 3:1
  // contrast with the background around the field (WCAG 1.4.11). A field on a
  // solid color is checked here. A field on an image or a gradient goes into
  // `candidates`, and its contrast is measured from pixels (see edgeCandidate).
  fieldEdges() {
    const problems = [],
      candidates = [];
    for (const e of document.querySelectorAll(this.TEXT_FIELD)) {
      if (!this.visible(e) || e.disabled || e.closest('[aria-hidden="true"]')) continue; // 1.4.11 exempts inactive ones
      const edges = this.edgeColors(getComputedStyle(e)),
        around = this.background(e.parentElement);
      if (!edges.length) {
        problems.push(['field-edge', this.label(e) + ' has no border or fill, so an empty one cannot be seen']);
        continue;
      }
      if (!around) {
        candidates.push(this.edgeCandidate(e, edges));
        continue;
      }
      const contrast = Math.max(...edges.map((x) => this.ratioBetween(this.over(x, around), around)));
      if (contrast < this.EDGE_NEEDS)
        problems.push([
          'field-edge',
          `${this.label(e)}: its edge is ${contrast.toFixed(2)}:1 against the background around it (needs 3)`,
        ]);
    }
    return { problems, candidates };
  },

  EDGE_NEEDS: 3,
  EDGE_RING: 3, // how far outside a field's box its surroundings are sampled, in px

  // The colors that can mark a field's edge: each drawn side of its border, then its fill.
  edgeColors(c) {
    const sides = ['Bottom', 'Top', 'Left', 'Right'].filter(
      (s) => parseFloat(c['border' + s + 'Width']) >= 1 && c['border' + s + 'Style'] !== 'none',
    );
    return [...sides.map((s) => c['border' + s + 'Color']), c.backgroundColor]
      .map((x) => this.rgba(x))
      .filter((x) => x[3] > 0);
  },

  // A field over an image or gradient, measured like text (see pixelCandidate): the color of its edge (the most
  // opaque one, the bottom border first) against the pixels in a thin ring just outside its box.
  edgeCandidate(e, edges) {
    const color = edges.reduce((best, x) => (x[3] > best[3] ? x : best)),
      box = e.getBoundingClientRect(),
      pinned = !!this.barOf(e),
      dx = pinned ? 0 : window.scrollX,
      dy = pinned ? 0 : window.scrollY,
      ring = this.EDGE_RING;
    const rects = [
      [box.left - ring, box.top - ring, box.width + 2 * ring, ring],
      [box.left - ring, box.bottom, box.width + 2 * ring, ring],
      [box.left - ring, box.top, ring, box.height],
      [box.right, box.top, ring, box.height],
    ];
    return {
      color,
      ratio: null,
      need: this.EDGE_NEEDS,
      label: this.label(e),
      pinned,
      rects: rects.map(([x, y, w, h]) => [x + dx, y + dy, w, h]),
    };
  },

  // Hides every letter on the page. A theme can force its colors with !important rules in a style
  // sheet. If an element also has an inline !important style, the browser uses the inline style.
  // For this reason, the function writes its styles inline. The caller adds a style sheet that hides
  // pseudo-elements and drawings. restoreText puts the old inline styles back.
  hideAllText() {
    window.__scSaved = [];
    const props = ['color', '-webkit-text-fill-color', 'text-shadow', 'text-decoration', '-webkit-text-stroke'];
    for (const e of document.querySelectorAll('body *')) {
      if (e.closest('svg')) continue;
      window.__scSaved.push([e, props.map((p) => [e.style.getPropertyValue(p), e.style.getPropertyPriority(p)])]);
      for (const p of props)
        e.style.setProperty(p, p === 'color' || p.endsWith('fill-color') ? 'transparent' : 'none', 'important');
    }
  },

  restoreText() {
    const props = ['color', '-webkit-text-fill-color', 'text-shadow', 'text-decoration', '-webkit-text-stroke'];
    for (const [e, old] of window.__scSaved || [])
      props.forEach((p, i) => e.style.setProperty(p, old[i][0], old[i][1]));
    window.__scSaved = [];
  },

  // Returns the contrast between drawn (SVG) text and the shape under the
  // middle of the text. If no filled shape is there, the text is compared with
  // the background of the drawing. Returns null if that background is unknown.
  //
  // Measuring pixels would give a wrong result here. The letters can touch an
  // outline in the drawing, such as the border of a stamp.
  drawnTextRatio(e, ink) {
    const r = e.getBoundingClientRect();
    const under = document
      .elementsFromPoint(r.left + r.width / 2, r.top + r.height / 2)
      .filter((x) => x !== e && x.ownerSVGElement && /^(rect|circle|ellipse|path|polygon)$/i.test(x.tagName))
      .find((x) => this.rgba(getComputedStyle(x).fill)[3] > 0.5);
    const bg = under ? this.rgba(getComputedStyle(under).fill) : this.background(e.ownerSVGElement);
    return bg ? this.ratioBetween(this.over(ink, bg.slice(0, 3).concat([1])), bg.slice(0, 3).concat([1])) : null;
  },

  // True if something unrelated (a bar, a menu) is drawn over the middle of the visible part of
  // the element, so a picture of the window would show that and not the element's background.
  coveredByOther(e) {
    return !this.visiblePart(e) || this.coveredBy(e) !== '';
  },

  // The CSS color of the letters. Drawn (SVG) text uses its fill, and other
  // text uses the text fill color.
  paintColor(e, style) {
    return e.ownerSVGElement ? style.fill : style.webkitTextFillColor || style.color;
  },

  // False for text painted fully transparent (nothing to read, so nothing to measure).
  painted(e) {
    const c = getComputedStyle(e);
    return this.rgba(this.paintColor(e, c))[3] > 0;
  },

  // True if any of the box is inside the window.
  inWindow(r) {
    return r.bottom > 0 && r.right > 0 && r.top < window.innerHeight && r.left < window.innerWidth;
  },

  // Returns one rectangle for each line of text, in window coordinates. The
  // background is measured inside these rectangles. A rectangle stops at the
  // border of the element. If the element is in a scroll area, the rectangle
  // also stops at the edge of that area.
  sampleRects(e) {
    const box = e.getBoundingClientRect(),
      c = getComputedStyle(e),
      range = document.createRange(),
      grow = this.PIXEL_MARGIN,
      out = [];
    // One more pixel in from each border, for the soft edge of a border, outline, or shadow.
    const edge = this.PIXEL_EDGE;
    const clip = this.clippedRect(e);
    if (!clip) return out;
    const inner = {
      left: Math.max(clip.left, box.left + (parseFloat(c.borderLeftWidth) || 0) + edge),
      top: Math.max(clip.top, box.top + (parseFloat(c.borderTopWidth) || 0) + edge),
      right: Math.min(clip.right, box.right - (parseFloat(c.borderRightWidth) || 0) - edge),
      bottom: Math.min(clip.bottom, box.bottom - (parseFloat(c.borderBottomWidth) || 0) - edge),
    };
    // Read only the text directly in this element. A child, such as a plate or
    // a tag, has a separate color and edge, and is measured separately.
    for (const n of [...e.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
      range.selectNodeContents(n);
      for (const r of range.getClientRects()) {
        // Grown only by PIXEL_MARGIN: any more reaches a neighbor's edge, such as a plate beside
        // the text or the border of a tape on the line above.
        const left = Math.max(r.left - grow, inner.left),
          top = Math.max(r.top - grow, inner.top),
          right = Math.min(r.right + grow, inner.right),
          bottom = Math.min(r.bottom + grow, inner.bottom);
        if (right > left && bottom > top) out.push([left, top, right - left, bottom - top]);
      }
    }
    return out;
  },
});
