// Things drawn on surfaces: stamps, attached parts, and ruled lines.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // [surface]: controls and text must sit on a data-surface (or on app chrome).
  // Only judged on pages that declare surfaces at all.
  surfaceProblems() {
    if (!document.querySelector('[data-surface]')) return [];
    const out = [],
      seen = new Set(),
      chrome = '[data-topbar], [data-chrome], .menu, [role=menu], [role=dialog], nav';
    for (const e of [...document.querySelectorAll(this.CONTROL_SELECTOR)].concat(this.textElements())) {
      if (!this.visible(e) || e.closest(chrome) || e.closest('svg')) continue;
      const painted = this.paintedAncestor(e);
      if (painted && (painted.closest('[data-surface]') || painted.closest(chrome))) continue;
      const key = this.name(e) + ' ' + this.text(e, 25);
      if (!seen.has(key)) {
        seen.add(key);
        out.push(['surface', 'needs a data-surface behind it: ' + this.label(e)]);
      }
    }
    return out;
  },

  // [attached]: a part (data-part-of="<selector>": a tab of a sheet, a stub of a tag,
  // a pencil on a record) must touch or overlap the box of the object it belongs to.
  attachedProblems() {
    const out = [],
      judged = new Set();
    for (const part of this.showing('[data-part-of]')) {
      const selector = part.getAttribute('data-part-of');
      let owner;
      try {
        owner = part.closest(selector) || document.querySelector(selector);
      } catch {
        out.push(['attached', this.name(part) + ' has a data-part-of that is not a selector: ' + selector]);
        continue;
      }
      if (!owner || !this.visible(owner)) {
        out.push(['attached', this.name(part) + ' belongs to ' + selector + ', which is not showing']);
        continue;
      }
      // If a part is in a strip that scrolls sideways, the check measures
      // whether the strip touches the sheet. The check does not measure a tab
      // on its own, because the tab can be scrolled out of view.
      const subject = this.scrollStripOf(part, owner) || part;
      if (judged.has(subject)) continue;
      judged.add(subject);
      const a = subject.getBoundingClientRect(),
        b = this.paintedRect(owner);
      const gap = Math.max(a.left - b.right, b.left - a.right, a.top - b.bottom, b.top - a.bottom, 0);
      if (gap > this.ATTACHED_GAP)
        out.push([
          'attached',
          this.name(subject) + ' floats ' + Math.round(gap) + 'px away from ' + selector + ' it belongs to',
        ]);
    }
    return out;
  },

  // Returns one box that is big enough to hold an element and its outer
  // box-shadows. A page can use these shadows to make an element look like a
  // stack of paper sheets.
  paintedRect(e) {
    const r = e.getBoundingClientRect(),
      grow = { left: 0, right: 0, top: 0, bottom: 0 };
    const shadows = getComputedStyle(e).boxShadow;
    if (shadows && shadows !== 'none') {
      for (const one of shadows.split(/,(?![^(]*\))/)) {
        if (/inset/.test(one)) continue;
        const [dx, dy, blur = 0, spread = 0] = (one.replace(/rgba?\([^)]*\)/g, '').match(/-?[\d.]+px/g) || []).map(
          parseFloat,
        );
        grow.left = Math.max(grow.left, spread + blur - dx);
        grow.right = Math.max(grow.right, spread + blur + dx);
        grow.top = Math.max(grow.top, spread + blur - dy);
        grow.bottom = Math.max(grow.bottom, spread + blur + dy);
      }
    }
    return {
      left: r.left - grow.left,
      right: r.right + grow.right,
      top: r.top - grow.top,
      bottom: r.bottom + grow.bottom,
    };
  },

  // The nearest ancestor of a part (below its owner) that scrolls sideways, or null.
  scrollStripOf(part, owner) {
    for (let x = part.parentElement; x && x !== owner && x !== document.body; x = x.parentElement)
      if (/^(auto|scroll)$/.test(getComputedStyle(x).overflowX)) return x;
    return null;
  },

  // Finds the y position of the baseline of a line of text. The ascent of the
  // font gives the distance from the top of the line to the baseline.
  baselineOf(rect, style) {
    if (!this._ruler) this._ruler = document.createElement('canvas').getContext('2d');
    this._ruler.font = style.font;
    return rect.top + this._ruler.measureText('x').fontBoundingBoxAscent;
  },

  // [ruled-align]: on a ruled surface, the baseline of each line of text must
  // fall within a few pixels of a ruled line. data-ruled is the distance from
  // each ruled line to the next (px). data-ruled-offset is the distance from
  // the top edge of the surface to the first ruled line (px). If a surface has
  // no data-ruled-offset, that distance is its top padding plus its CSS
  // background position.
  ruledAlignProblems() {
    const out = [];
    for (const surface of this.showing('[data-ruled]')) {
      const pitch = parseFloat(surface.getAttribute('data-ruled'));
      if (!(pitch > 0)) continue;
      const c = getComputedStyle(surface),
        top = surface.getBoundingClientRect().top;
      const offset = surface.hasAttribute('data-ruled-offset')
        ? parseFloat(surface.getAttribute('data-ruled-offset'))
        : (parseFloat(c.paddingTop) || 0) + (parseFloat(c.backgroundPositionY) || 0);
      const drifting = new Set();
      for (const e of this.textElements().filter((x) => surface.contains(x))) {
        const range = document.createRange();
        for (const n of [...e.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
          range.selectNodeContents(n);
          for (const r of range.getClientRects()) {
            const from = (((this.baselineOf(r, getComputedStyle(e)) - top - offset) % pitch) + pitch) % pitch;
            const off = Math.min(from, pitch - from);
            if (off > this.RULED_TOLERANCE && !drifting.has(e)) {
              drifting.add(e);
              out.push(['ruled-align', 'text is ' + Math.round(off) + 'px off the ruled lines: ' + this.label(e)]);
            }
          }
        }
      }
    }
    return out;
  },

  // [stamp]: an ink impression must lie fully inside its surface.
  stampProblems() {
    const out = [];
    for (const e of this.showing('[data-stamp]')) {
      const host = e.closest('[data-surface]');
      if (!host) {
        out.push(['stamp', 'stamp is not on a data-surface: ' + this.name(e)]);
        continue;
      }
      const r = e.getBoundingClientRect(),
        h = host.getBoundingClientRect();
      if (r.left < h.left - 1 || r.right > h.right + 1 || r.top < h.top - 1 || r.bottom > h.bottom + 1)
        out.push(['stamp', 'stamp hangs outside its surface: ' + this.name(e) + ' "' + this.text(e, 20) + '"']);
    }
    return out;
  },
});
