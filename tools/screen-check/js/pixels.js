// Text over pictures: finding what to measure, hiding text, and where to sample.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Finds the boxes that can cut off or scroll an element. With `position: fixed` or `position: absolute`, an element
  // can be drawn outside a box that contains it. The search skips a box if the element is drawn outside it.
  clippingBoxes(e) {
    const boxes = [];
    let { position } = getComputedStyle(e);
    for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
      const c = getComputedStyle(a);
      const canLeave = position === 'fixed' || (position === 'absolute' && c.position === 'static');
      if (canLeave && !this.holdsFixedParts(c)) continue;
      position = c.position;
      if (c.overflowX !== 'visible' || c.overflowY !== 'visible') boxes.push(a);
    }
    return boxes;
  },

  // A browser usually measures the position of a `position: fixed` element from the edges of the window. If a box
  // around the element has a style such as `transform`, the browser measures from the edges of that box. Returns true
  // if the box has one of those styles.
  holdsFixedParts(c) {
    const styles = [c.transform, c.translate, c.rotate, c.scale, c.perspective, c.filter, c.backdropFilter];
    return (
      styles.some((style) => style && style !== 'none') ||
      /paint|layout|strict|content/.test(c.contain) ||
      /transform|translate|rotate|scale|perspective|filter/.test(c.willChange)
    );
  },

  // The element's box cut down to what its scroll and clip areas show (the window
  // is not counted), or null if none of it shows.
  clippedRect(e) {
    const r = e.getBoundingClientRect();
    let part = { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    for (const a of this.clippingBoxes(e)) {
      const c = getComputedStyle(a);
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

  // Searches the whole page for text that axe cannot judge. axe cannot work out the contrast of text over an image or a
  // gradient. axe also skips some elements for other reasons, and the caller passes their selectors in `unjudged`.
  // Returns {candidates: [{color, large, label, rects}], unmeasurable: [label], outOfSight: [label], covered: [label]}.
  // The background is measured inside `rects`. sampleRects chooses the rectangles.
  pixelCandidates(unjudged) {
    const chosen = new Set(), // each element is measured: the same words can sit on two backgrounds
      fields = [],
      unmeasurable = [],
      outOfSight = [],
      covered = [];
    const add = (e) => chosen.add(e);
    const known = window.__scKnown || new Map();
    for (const e of this.textElements()) if (!e.closest('[data-bg]') && !this.background(e)) add(e);
    for (const selector of unjudged) {
      const e = document.querySelector(selector);
      if (!e) continue;
      if (this.ownText(e)) add(e);
      else if (e.matches(this.TEXT_FIELD)) fields.push(e);
      else unmeasurable.push(this.label(e));
    }
    const candidates = fields.map((e) => this.fieldCandidate(e)).filter(Boolean);
    const covers = this.possibleCovers();
    const { scrollX, scrollY } = window;
    const scrollToStart = () => window.scrollTo({ left: scrollX, top: scrollY, behavior: 'instant' });
    for (const e of chosen.values()) {
      if (!this.painted(e)) continue;
      // When the page scrolls, a sticky bar can end up at a different place in the window. If the text is in a bar, the
      // tool scrolls the page back to its starting position and then measures the text. pixel.py also takes its picture
      // of the bars with the page at the starting position.
      if (this.barOf(e)) scrollToStart();
      if (this.scrolledAway(e)) {
        if (known.get(e) !== this.wordsAndColor(e)) outOfSight.push(this.label(e));
        continue;
      }
      const lines = this.sampleRects(e);
      const rects = this.uncoveredRects(e, lines, covers);
      if (lines.length && !rects.length) {
        if (!known.has(e)) covered.push(this.label(e));
        continue;
      }
      candidates.push(this.pixelCandidate(e, rects));
    }
    scrollToStart();
    return { candidates, unmeasurable, outOfSight, covered };
  },

  DRAWN_TEXT: 'svg text, svg tspan, svg textPath',

  // Returns the words of an element and their color.
  wordsAndColor(e) {
    return this.paintColor(e, getComputedStyle(e)) + ' ' + this.ownText(e);
  },

  // Saves a list of the text on the page before the tool clicks something. The click can open a menu on top of that
  // text. If the menu hides a whole piece of text, pixelCandidates skips that text because nobody can read it.
  rememberTexts() {
    const texts = [...this.textElements(), ...document.querySelectorAll(this.DRAWN_TEXT)],
      memo = new Map();
    window.__scKnown = new Map(texts.filter((e) => this.shown(e, memo)).map((e) => [e, this.wordsAndColor(e)]));
  },

  // Returns true if every line of the text is scrolled out of sight.
  scrolledAway(e) {
    const part = this.clippedRect(e),
      box = e.getBoundingClientRect();
    if (!part) return true;
    const cut = part.right - part.left < box.width - 1 || part.bottom - part.top < box.height - 1;
    return cut && !this.sampleRects(e).length;
  },

  // Returns what pixel.py needs to measure the contrast of one piece of text. The color is read now, because the tool
  // hides the text before it takes a picture. The caller passes `rects` in window coordinates. If the text is in a
  // fixed or sticky bar, the returned rectangles stay in window coordinates. If the text is anywhere else, the returned
  // rectangles are changed to page coordinates. If the text is in a drawing, this function works out the contrast
  // itself. It compares the color of the text with the color of the shape under the text.
  pixelCandidate(e, rects) {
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
      rects: rects.map(([x, y, w, h]) => [x + dx, y + dy, w, h]),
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
    const stack = this.withPointer([e], () => document.elementsFromPoint(r.left + r.width / 2, r.top + r.height / 2));
    const under = stack
      // The list starts with the top element. If a shape comes before the text in the list, the shape covers the text.
      .slice(stack.indexOf(e) + 1)
      .filter((x) => x.ownerSVGElement && /^(rect|circle|ellipse|path|polygon)$/i.test(x.tagName))
      .find((x) => this.rgba(getComputedStyle(x).fill)[3] > 0.5);
    const bg = under ? this.rgba(getComputedStyle(under).fill) : this.background(e.ownerSVGElement);
    return bg ? this.ratioBetween(this.over(ink, bg.slice(0, 3).concat([1])), bg.slice(0, 3).concat([1])) : null;
  },

  // elementsFromPoint leaves out an element that ignores the pointer. This function makes each of `elements` accept
  // clicks, runs `read`, and puts the old styles back. Returns what `read` returned.
  withPointer(elements, read) {
    const saved = elements.map((e) => [e, e.hasAttribute('style'), e.style.cssText]);
    for (const e of elements) e.style.setProperty('pointer-events', 'auto', 'important');
    const result = read();
    for (const [e, hadStyle, cssText] of saved) {
      e.style.cssText = cssText;
      // Chromium (https://www.chromium.org/) writes the `style` attribute late. If removeAttribute runs before the
      // browser writes the attribute, the attribute stays. hasAttribute makes the browser write the attribute first.
      if (!hadStyle && e.hasAttribute('style')) e.removeAttribute('style');
    }
    return result;
  },

  // Returns true if the text is inert. The `inert` attribute can be on the text itself or on a box around the text.
  // While a modal dialog is open, all the text outside the dialog is inert too. elementsFromPoint never returns an
  // inert element.
  isInert(e) {
    const modal = document.querySelector('dialog:modal');
    return !!e.closest('[inert]') || (!!modal && !modal.contains(e));
  },

  // Finds the parts of the text that a person can see, and returns a rectangle for each part. The rectangles use window
  // coordinates. Each line of text is cut into pieces about as wide as the line is tall. The tool measures contrast
  // from a picture of the page. If an open menu or another element covers a piece, the picture does not show the
  // background of that piece. The piece is then cut into quarters, and each covered quarter is left out.
  //
  // Text under a fixed or sticky bar is kept, because strips_for in pixel.py hides the bar before it takes the picture.
  // If one bar covers the text of another bar, the covered text is left out.
  uncoveredRects(e, lines, covers) {
    const inBar = !!this.barOf(e);
    const near = this.coversNear(e, lines, covers, inBar);
    if (!near.length) return lines;
    const solid = near.filter((other) => {
      const style = getComputedStyle(other);
      return style.pointerEvents === 'none' && this.isSolid(other, style, e);
    });
    const pieces = lines.flatMap(([x, y, width, height]) => {
      const count = Math.ceil(width / height);
      return Array.from({ length: count }, (_, n) => [x + (n * width) / count, y, width / count, height]);
    });
    const start = window.scrollY;
    const topNow = (y) => (inBar ? y : y + start - window.scrollY);
    const coveredNow = ([x, y, width, height]) => this.isPieceCovered(e, [x, topNow(y), width, height], inBar);
    const visibleParts = (piece) => {
      if (!inBar) this.bringIntoWindow(topNow(piece[1]), piece[3]);
      return coveredNow(piece) ? this.quarters(piece).filter((quarter) => !coveredNow(quarter)) : [piece];
    };
    const uncovered = this.withPointer([e, ...solid], () => pieces.flatMap(visibleParts));
    return uncovered.map(([x, y, width, height]) => [x, topNow(y), width, height]);
  },

  // The browser finds the element at a point only if the point is inside the window.
  bringIntoWindow(top, height) {
    if (top < 0 || top + height > window.innerHeight)
      window.scrollBy({ top: top - window.innerHeight / 2, behavior: 'instant' });
  },

  // Returns each element that can be drawn over text. Also returns the box that each element draws in. The boxes use
  // page coordinates. Asking the browser what lies at a point is slow on a long page, so the tool compares boxes first.
  // If the tool cannot work out a box, the tool uses a box without limits.
  possibleCovers() {
    const { scrollX, scrollY } = window;
    const anywhere = { left: -Infinity, top: -Infinity, right: Infinity, bottom: Infinity };
    return [...document.body.querySelectorAll('*')].flatMap((e) => {
      const style = getComputedStyle(e);
      if (style.visibility === 'hidden' || this.isLeftOut(e)) return [];
      // TODO: find every solid cover that ignores the pointer. The tool finds a cover only if the cover has a solid
      // background color or one linear gradient of solid `rgb()` colors. The tool measures any other cover as background, and
      // can then report readable text by mistake.
      if (style.pointerEvents === 'none' && !this.isSolid(e, style, e.parentElement)) return [];
      const boxes = this.drawnParts(e).map((part) => this.partBox(e, part) || anywhere);
      if (this.fills(e, style) || this.hasBorder(style)) boxes.push(this.ownBox(e, style) || anywhere);
      return boxes.map(({ left, top, right, bottom }) => ({
        e,
        left: left + scrollX,
        top: top + scrollY,
        right: right + scrollX,
        bottom: bottom + scrollY,
      }));
    });
  },

  // Returns the box that the element draws in, in window coordinates. A line in a drawing is wider than the box that
  // the browser gives, so the box grows. Returns null for a line with a marker, such as an arrow head.
  ownBox(e, style) {
    const r = e.getBoundingClientRect();
    if (!e.ownerSVGElement || style.stroke === 'none') return r;
    const marked = [style.markerStart, style.markerMid, style.markerEnd].some((marker) => marker !== 'none');
    if (marked || style.strokeWidth.includes('%')) return null;
    const m = e.getScreenCTM?.();
    const scale = m ? Math.max(Math.hypot(m.a, m.b), Math.hypot(m.c, m.d), 1) : 1;
    // A sharp corner can reach out by the line width times half of the miter limit.
    const pad = parseFloat(style.strokeWidth) * scale * Math.max(parseFloat(style.strokeMiterlimit) / 2, 1);
    return { left: r.left - pad, top: r.top - pad, right: r.right + pad, bottom: r.bottom + pad };
  },

  // Returns the box that holds a ::before or ::after part of the element, in window coordinates. Returns null if the
  // tool cannot work out where the part is drawn. A part that is turned or scaled is one example.
  partBox(e, part) {
    const c = getComputedStyle(e, part);
    if (/^(fixed|sticky)$/.test(c.position) || this.isMoved(c) || this.isShifted(c, getComputedStyle(e))) return null;
    for (let a = e; a; a = a.parentElement) if (this.isMoved(getComputedStyle(a))) return null;
    return c.position === 'absolute' ? this.absoluteBox(e, c) : this.flowBox(e, c);
  },

  // Returns true if the style turns, scales, or shifts the box after the layout.
  isMoved(c) {
    // Zoom changes the size and the position that a box is drawn at, but not the values in its style.
    if (c.zoom && c.zoom !== '1') return true;
    return [c.transform, c.translate, c.rotate, c.scale].some((value) => value && value !== 'none');
  },

  // Returns true if the style can move a ::before or ::after part away from its element. A negative `text-indent` moves
  // the part sideways. A length in `vertical-align` moves the part up or down.
  isShifted(c, host) {
    // An indent written with `calc()` can be negative, and `parseFloat` cannot read it.
    if ([c.textIndent, host.textIndent].some((indent) => !(parseFloat(indent) >= 0))) return true;
    return !/^[a-z-]+$/.test(c.verticalAlign);
  },

  // Returns the box that the browser measures an absolute part from. That box is the nearest one around the part that
  // is positioned. Returns the root element if no box is positioned. Returns null if the tool cannot tell which box.
  holderOf(e) {
    for (let a = e; a !== document.documentElement; a = a.parentElement) {
      const style = getComputedStyle(a);
      // These two styles can position a part from this box, or not, and browsers differ.
      if ([style.containerType, style.contentVisibility].some((v) => v && !/^(normal|visible)$/.test(v))) return null;
      // The box of an inline element can be broken over two lines.
      if (style.position !== 'static' || this.holdsFixedParts(style)) return this.startsAtLeft(style) ? a : null;
    }
    return this.startsAtLeft(getComputedStyle(document.documentElement)) ? document.documentElement : null;
  },

  // Returns true if the browser measures the `left` value of a part from the left side of the box around it. The
  // function returns false for an inline box, because the box can be broken over two lines. The function returns false
  // for text that is read from right to left or from top to bottom, because the browser can ignore `left` there.
  startsAtLeft(style) {
    return style.display !== 'inline' && style.direction === 'ltr' && style.writingMode === 'horizontal-tb';
  },

  // Returns the point, in window coordinates, that the positions in a holder start from. The browser leaves the border
  // of the holder out.
  originOf(holder) {
    if (holder === document.documentElement) return [-window.scrollX, -window.scrollY];
    const r = holder.getBoundingClientRect();
    return [r.left + holder.clientLeft - holder.scrollLeft, r.top + holder.clientTop - holder.scrollTop];
  },

  // Returns the box of an absolute part. The browser gives the position and the size of such a part in pixels.
  absoluteBox(e, c) {
    const holder = this.holderOf(e);
    // If the style gives a part a grid area, the browser positions the part from that area.
    const placed = [c.gridRowStart, c.gridRowEnd, c.gridColumnStart, c.gridColumnEnd].some((line) => line !== 'auto');
    if (!holder || placed) return null;
    const [x, y] = this.originOf(holder);
    const edged = c.boxSizing === 'content-box';
    const sum = (...values) => values.reduce((total, value) => total + parseFloat(value), 0);
    const left = x + sum(c.left, c.marginLeft);
    const top = y + sum(c.top, c.marginTop);
    const width = sum(
      c.width,
      ...(edged ? [c.paddingLeft, c.paddingRight, c.borderLeftWidth, c.borderRightWidth] : []),
    );
    const height = sum(
      c.height,
      ...(edged ? [c.paddingTop, c.paddingBottom, c.borderTopWidth, c.borderBottomWidth] : []),
    );
    const box = { left, top, right: left + width, bottom: top + height };
    return Object.values(box).every(Number.isFinite) ? box : null;
  },

  // Returns true if the style of a part, or of its element, can put the part above the element or to the left of it, or
  // far to the right.
  canStray(c, host) {
    const margins = [c.marginTop, c.marginRight, c.marginBottom, c.marginLeft];
    if (c.float !== 'none' || c.position !== 'static' || margins.some((margin) => parseFloat(margin) < 0)) return true;
    if (/flex|grid/.test(host.display) || host.direction === 'rtl' || host.writingMode !== 'horizontal-tb') return true;
    // A block in an inline element is as wide as the box around the element.
    return host.display === 'inline' && !c.display.startsWith('inline');
  },

  // A part that is not absolute is laid out with the content of its element. The part then lies in the box of the
  // element, or runs past the right or bottom side of the box. Returns null if the style of the part or of the element
  // can put the part somewhere else.
  flowBox(e, c) {
    const host = getComputedStyle(e);
    const r = e.getBoundingClientRect();
    if (this.canStray(c, host) || (!r.width && !r.height)) return null;
    // The edges of an inline part can reach above and below its line. A part with a small line height can also reach
    // past its line. The box of an inline element does not grow around a tall part, so the height and the margins of
    // the part count there.
    const extra = [c.paddingTop, c.paddingBottom, c.borderTopWidth, c.borderBottomWidth];
    if (host.display === 'inline') extra.push(c.height, c.marginTop, c.marginBottom, c.fontSize);
    const overshoot = Math.max(0, 1.5 * parseFloat(c.fontSize) - parseFloat(c.lineHeight)) || 0;
    const pad = extra.reduce((total, value) => total + (parseFloat(value) || 0), overshoot);
    return {
      left: r.left - pad,
      top: r.top - pad,
      right: Math.max(r.right, r.left + e.scrollWidth) + pad,
      bottom: Math.max(r.bottom, r.top + e.scrollHeight) + pad,
    };
  },

  // Returns the elements from `covers` that can be drawn over one of the lines of the text.
  coversNear(e, lines, covers, inBar) {
    const { scrollX, scrollY } = window;
    const overlaps = (cover) =>
      lines.some(([x, y, width, height]) => {
        const [left, top] = [x + scrollX, y + scrollY];
        return cover.left < left + width && left < cover.right && cover.top < top + height && top < cover.bottom;
      });
    // A bar moves when the page scrolls, so the saved boxes do not fit text in a bar.
    return covers
      .filter((cover) => inBar || overlaps(cover))
      .map((cover) => cover.e)
      .filter((other, n, all) => all.indexOf(other) === n && this.canCover(other, e, inBar));
  },

  // Returns true if `other` can be drawn over the words of `e`. A box around the text is behind the text. pixel.py
  // hides a fixed or sticky bar before it takes the picture, so a bar counts only for text in a bar.
  canCover(other, e, inBar) {
    return !other.contains(e) && !this.isDrawnBehind(other, e) && (inBar || !this.barOf(other));
  },

  // Returns true if `other` is inside `e` and is drawn behind the words of `e`. A negative `z-index` does that, but
  // only on a positioned box or on a child of a flex or grid box.
  isDrawnBehind(other, e) {
    if (other === e || !e.contains(other)) return false;
    const style = getComputedStyle(other);
    const stacked = style.position !== 'static' || /flex|grid/.test(getComputedStyle(other.parentElement).display);
    return (stacked && Number(style.zIndex) < 0) || this.isDrawnBehind(other.parentElement, e);
  },

  // Cuts a rectangle into four equal parts.
  quarters([x, y, width, height]) {
    const [w, h] = [width / 2, height / 2];
    return [x, x + w].flatMap((left) => [y, y + h].map((top) => [left, top, w, h]));
  },

  // Checks nine points on a piece of text: the middle, the four corners, and the middle of each side. Returns true if
  // something is drawn over any of the nine points.
  //
  // TODO: find a thin line or a small dot that lies between the points. In WebKit (https://webkit.org/), also find a
  // line that reaches outside an absolute drawing, because elementsFromPoint leaves out that part of the line. If the
  // tool misses a line or a dot, the tool measures the line or the dot as part of the background. The tool can then
  // report a contrast problem for text that is easy to read.
  isPieceCovered(e, [x, y, width, height], inBar) {
    const across = [x + 1, x + width / 2, x + width - 1];
    const down = [y + 1, y + height / 2, y + height - 1];
    return across.some((left) => down.some((top) => this.isCovered(e, left, top, inBar)));
  },

  // Returns true if something is drawn over the text at this point. Rotated text leaves the corners of its rectangle
  // empty. For a point in an empty corner, the function returns false.
  isCovered(e, x, y, inBar) {
    // Asking for the top element is much faster than asking for every element at the point.
    if (document.elementFromPoint(x, y) === e) return false;
    const stack = document.elementsFromPoint(x, y);
    // elementsFromPoint leaves out inert text. If the text is inert, the tool first skips the boxes that contain the
    // text. The tool then treats every other element at the point as if it is in front of the text.
    const at = stack.indexOf(e);
    const above = at < 0 && this.isInert(e) ? stack : stack.slice(0, Math.max(at, 0));
    return above.some((other) => this.canCover(other, e, inBar) && this.paints(other, x, y));
  },

  // Returns true if an element draws something besides text at this point: a picture, a drawing, a background, or a
  // border.
  paints(e, x, y) {
    if (this.isLeftOut(e)) return false;
    const style = getComputedStyle(e);
    if (this.fills(e, style)) return true;
    if (e.ownerSVGElement) return false;
    return this.drawnParts(e).length > 0 || this.onBorder(style, e.getBoundingClientRect(), x, y);
  },

  // Returns true if the element is faded out or is text in a drawing. Such an element never counts as a cover.
  isLeftOut(e) {
    return this.fadedOut(e) || e.matches(this.DRAWN_TEXT);
  },

  // Returns true if an element draws a picture, a drawing, or a background inside its box.
  fills(e, style) {
    if (e.ownerSVGElement) return this.paintsShape(style);
    if (e.matches('img, video, canvas, iframe, embed, object')) return true;
    return style.backgroundImage !== 'none' || this.rgba(style.backgroundColor)[3] > 0;
  },

  // Returns which of the ::before and ::after parts of the element draw a background or a border.
  drawnParts(e) {
    return ['::before', '::after'].filter((part) => {
      const c = getComputedStyle(e, part);
      return c.content !== 'none' && (c.backgroundImage !== 'none' || this.edgeColors(c).length > 0);
    });
  },

  // Returns true if the style gives the box a border on any side.
  hasBorder(style) {
    return ['Top', 'Right', 'Bottom', 'Left'].some(
      (side) => parseFloat(style[`border${side}Width`]) > 0 && style[`border${side}Style`] !== 'none',
    );
  },

  // Returns true if the element paints over everything behind its box. If a see-through box holds the element and not
  // the text, the text shows through. A see-through box around both of them fades them together.
  isSolid(e, style, text) {
    for (let a = e; a && !a.contains(text); a = a.parentElement)
      if (Number(getComputedStyle(a).opacity) < 1) return false;
    return this.rgba(style.backgroundColor)[3] === 1 || this.isOpaqueGradient(style);
  },

  // Returns true if the background is one linear gradient that fills the box and uses only solid colors.
  isOpaqueGradient(style) {
    if (style.backgroundRepeat !== 'repeat' || style.backgroundClip !== 'border-box') return false;
    // The browser writes most solid colors as `rgb()` and see-through ones as `rgba()`. The `rgb()` colors are taken
    // out first, because the pattern allows no other brackets.
    return /^linear-gradient\([^()]*\)$/.test(style.backgroundImage.replace(/rgb\([^()]*\)/g, ''));
  },

  // Returns true if the element shows a border at the point.
  onBorder(style, box, x, y) {
    const depth = { Top: y - box.top, Right: box.right - x, Bottom: box.bottom - y, Left: x - box.left };
    return Object.entries(depth).some(
      ([side, d]) =>
        d <= parseFloat(style[`border${side}Width`]) &&
        style[`border${side}Style`] !== 'none' &&
        this.rgba(style[`border${side}Color`])[3] > 0,
    );
  },

  // Returns true if a person can see the inside of a shape in a drawing. If the shape has `fill: none`, the function
  // checks the outline instead.
  paintsShape(c) {
    const [paint, opacity] = c.fill === 'none' ? [c.stroke, c.strokeOpacity] : [c.fill, c.fillOpacity];
    return paint.startsWith('url') || (paint !== 'none' && this.rgba(paint)[3] * opacity > 0);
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
        // Skip a rectangle that has no whole pixel inside. The tool can measure only whole pixels.
        if (Math.floor(right) > Math.ceil(left) && Math.floor(bottom) > Math.ceil(top))
          out.push([left, top, right - left, bottom - top]);
      }
    }
    return out;
  },
});
