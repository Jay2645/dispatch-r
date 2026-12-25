// The emergency stop, and content under fixed or sticky bars.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Returns true if a bar covers part of the target, nothing else covers it,
  // and the target is at least `size` px each way. A person can scroll such a
  // target out from under the bar. Returns false for a target that is in a bar.
  coveredOnlyByChrome(selector, size) {
    const e = document.querySelector(selector);
    if (!e || this.barOf(e)) return false;
    const r = e.getBoundingClientRect(),
      covers = new Set();
    if (r.width < size - 0.5 || r.height < size - 0.5) return false;
    for (let fx = 0.1; fx < 1; fx += 0.2)
      for (let fy = 0.1; fy < 1; fy += 0.2) {
        const hit = document.elementFromPoint(r.left + r.width * fx, r.top + r.height * fy);
        if (hit && hit !== e && !e.contains(hit) && !hit.contains(e)) covers.add(hit);
      }
    return covers.size > 0 && [...covers].every((x) => !!this.barOf(x));
  },

  // Hides or shows every fixed or sticky element, so a full-page picture is not crossed by bars.
  setBarsVisible(visible) {
    for (const e of document.querySelectorAll('body *')) {
      if (!/^(fixed|sticky)$/.test(getComputedStyle(e).position)) continue;
      if (visible) e.style.visibility = e.getAttribute('data-sc-vis') || '';
      else {
        e.setAttribute('data-sc-vis', e.style.visibility);
        e.style.visibility = 'hidden';
      }
      if (visible) e.removeAttribute('data-sc-vis');
    }
  },

  estopCount() {
    return document.querySelectorAll('[data-estop]').length;
  },

  // A showing control with more area than the stop's box `r`. The stop and what is inside it are not counted.
  largerControl(stop, r) {
    const area = r.width * r.height;
    return this.showing(this.CONTROL_SELECTOR).find((c) => {
      if (c === stop || stop.contains(c) || c.contains(stop)) return false;
      const b = c.getBoundingClientRect();
      return b.width * b.height > area;
    });
  },

  // True if the element or a box around it is fully transparent, so nothing of it can be seen.
  fadedOut(e) {
    for (let x = e; x; x = x.parentElement) if (+getComputedStyle(x).opacity === 0) return true;
    return false;
  },

  // [estop]: the emergency stop has to be showing and inside the window. It has
  // to be at least 44x44 px, and nothing may cover it.
  estop() {
    const out = [],
      vw = document.documentElement.clientWidth,
      vh = window.innerHeight;
    const shown = [...document.querySelectorAll('[data-estop]')].filter((e) => this.visible(e) && !this.fadedOut(e));
    if (!shown.length) return [['estop', 'emergency stop is not showing']];
    // the stop sits above a bottom job bar when there is one, so the gap is measured from the bar's top
    const bar = this.showing('[data-nav-level]')
      .map((g) => this.barOf(g))
      .find((b) => b && this.isBottomBar(b));
    const floor = bar ? bar.getBoundingClientRect().top : vh;
    for (const e of shown) {
      const r = e.getBoundingClientRect(),
        n = this.name(e);
      if (r.left < -0.5 || r.top < -0.5 || r.right > vw + 0.5 || r.bottom > vh + 0.5)
        out.push(['estop', 'emergency stop is not inside the window: ' + n]);
      if (r.width < 43.5 || r.height < 43.5)
        out.push([
          'estop',
          'emergency stop is smaller than 44x44: ' + n + ' ' + Math.round(r.width) + 'x' + Math.round(r.height),
        ]);
      if (floor - r.bottom > this.ESTOP_BOTTOM_GAP)
        out.push([
          'estop',
          'emergency stop is not pinned to the bottom of the ' +
            (bar ? 'job bar' : 'window') +
            ' (' +
            Math.round(floor - r.bottom) +
            'px above it, limit ' +
            this.ESTOP_BOTTOM_GAP +
            '): ' +
            n,
        ]);
      if (e.matches(':disabled, [aria-disabled=true]'))
        out.push(['estop', 'emergency stop is disabled; it never may be: ' + n]);
      // On a throttle the stop is the largest control; a dispatcher's panel may have larger ones.
      const bigger = this.showing('[data-region="throttle"]').length ? this.largerControl(e, r) : null;
      if (bigger)
        out.push([
          'estop',
          'emergency stop is smaller than ' + this.name(bigger) + '; it must be the largest control: ' + n,
        ]);
      const heading = this.showing('main h1, main h2, main h3, main [role=heading]')[0];
      if (heading && r.bottom < heading.getBoundingClientRect().top)
        out.push(['estop', 'emergency stop is above the first heading of the main content: ' + n]);
      const strip = (this.barOf(e) || e).getBoundingClientRect();
      if (vw >= this.WIDE && strip.height > this.ESTOP_STRIP_MAX)
        out.push([
          'estop',
          'pinned emergency stop strip is ' +
            Math.round(strip.height) +
            'px tall on a wide screen (limit ' +
            this.ESTOP_STRIP_MAX +
            '): ' +
            n,
        ]);
      const x = Math.min(Math.max(r.left + r.width / 2, 0), vw - 1),
        y = Math.min(Math.max(r.top + r.height / 2, 0), vh - 1);
      const hit = document.elementFromPoint(x, y);
      if (!hit || !(hit === e || e.contains(hit)))
        out.push(['estop', 'emergency stop is covered by ' + (hit ? this.name(hit) : 'nothing') + ': ' + n]);
    }
    return out;
  },

  // Returns the height of the emergency stop strip if it lies between a control
  // and the popup below. Returns 0 if the strip is anywhere else. A page can
  // open a popup below the strip to keep the strip in view. The check subtracts
  // this height from the gap between the control and the popup.
  estopStripBetween(trigger, popup) {
    for (const es of this.showing('[data-estop]')) {
      const strip = this.barOf(es) || es;
      const r = strip.getBoundingClientRect();
      if (r.top >= trigger.bottom - 1 && r.bottom <= popup.top + 1) return r.height;
    }
    return 0;
  },

  // Whether a bar sits in the top or the bottom half of the window.
  barSide(bar) {
    const r = bar.getBoundingClientRect();
    return r.top + r.height / 2 < window.innerHeight / 2 ? 'top' : 'bottom';
  },

  // Checks the bars on one side of the window, either 'top' or 'bottom'. When
  // the page is scrolled to its top, only a top bar can hide content for good.
  // When the page is scrolled to its bottom, only a bottom bar can. Anywhere
  // else, content under a bar can scroll back into view.
  coveredByBars(side) {
    const out = [],
      vw = window.innerWidth,
      vh = window.innerHeight;
    const content = [...document.querySelectorAll(this.CONTROL_SELECTOR)]
      .concat(this.textElements())
      .filter((e) => this.visible(e) && !this.barOf(e) && !e.closest('svg'));
    const seen = new Set();
    for (const e of content) {
      const r = e.getBoundingClientRect();
      if (r.bottom < 0 || r.top > vh || r.right < 0 || r.left > vw) continue;
      const l = Math.max(r.left, 0),
        t = Math.max(r.top, 0),
        rr = Math.min(r.right, vw),
        b = Math.min(r.bottom, vh);
      if (rr - l < 4 || b - t < 4) continue;
      for (const [x, y] of [
        [l + (rr - l) / 2, t + (b - t) / 2],
        [l + 2, t + 2],
        [rr - 2, b - 2],
      ]) {
        const hit = document.elementFromPoint(x, y);
        if (!hit || e === hit || e.contains(hit) || hit.contains(e)) continue;
        const bh = this.barOf(hit);
        if (bh && !e.contains(bh) && this.barSide(bh) === side) {
          const k = this.name(bh) + '|' + this.name(e) + this.text(e, 20);
          if (!seen.has(k)) {
            seen.add(k);
            out.push(['fixed-covers', this.name(bh) + ' covers ' + this.label(e)]);
          }
          break;
        }
      }
    }
    return out;
  },
});
