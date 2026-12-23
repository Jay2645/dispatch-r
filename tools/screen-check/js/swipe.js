// Finds points to start a swipe from, and finds what a swipe changed.
//
// This file is one JavaScript object literal. screencheck/session.py joins all
// the files in this folder into one object.
({
  // Returns the points where a swipe starts. They form a grid over the window
  // and stay away from the edges.
  swipeGrid(columns, rows) {
    const vw = document.documentElement.clientWidth,
      vh = window.innerHeight,
      out = [];
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < columns; c++)
        out.push([Math.round(((c + 0.5) * vw) / columns), Math.round(((r + 0.5) * vh) / rows)]);
    return out;
  },

  // The swipe check skips a point if this returns true. It returns true on
  // anything that a person drags, such as a slider or a map marked data-drag.
  // It also returns true on a fixed or sticky bar, such as the emergency stop.
  isDragSurface(x, y) {
    const e = document.elementFromPoint(x, y);
    return !!(e && (e.closest('[data-drag]') || e.matches('input[type=range]') || this.barOf(e)));
  },

  // The sum of the scroll positions of the window and everything under the point that scrolls.
  scrollSum(x, y, axis) {
    const key = axis === 'x' ? 'scrollLeft' : 'scrollTop';
    let sum = axis === 'x' ? window.scrollX : window.scrollY;
    for (let e = document.elementFromPoint(x, y); e; e = e.parentElement) sum += e[key] || 0;
    return sum;
  },

  // What is under a point where a swipe did nothing: the element and the touch-action that applies.
  swipeBlocker(x, y) {
    const e = document.elementFromPoint(x, y);
    if (!e) return 'nothing';
    let holder = e;
    while (holder && getComputedStyle(holder).touchAction === 'auto') holder = holder.parentElement;
    const action = holder ? getComputedStyle(holder).touchAction : 'auto';
    return (
      this.name(e) + ', touch-action ' + action + (holder && holder !== e ? ' (from ' + this.name(holder) + ')' : '')
    );
  },

  // Finds the element where a sideways swipe must move the scroller. The first
  // choice is the data-scroll-area around the scroller. The next is the card
  // around the scroller, and the last is the scroller itself.
  swipeAreaOf(scroller) {
    return scroller.closest('[data-scroll-area]') || scroller.closest('[data-card]') || scroller;
  },

  // Sideways scrollers: things that scroll sideways, each with the area around it that a sideways swipe should move it from.
  sidewaysAreas() {
    const out = [];
    for (const e of document.querySelectorAll('*')) {
      const c = getComputedStyle(e);
      if (!/(auto|scroll)/.test(c.overflowX) || e.scrollWidth <= e.clientWidth + 1 || !this.visible(e)) continue;
      const area = this.swipeAreaOf(e);
      e.setAttribute('data-sc-scroller', String(out.length));
      const r = area.getBoundingClientRect(),
        vw = document.documentElement.clientWidth,
        left = Math.max(r.left, 0),
        right = Math.min(r.right, vw);
      out.push({ index: out.length, name: this.name(e), left, right, top: r.top, bottom: r.bottom, height: r.height });
    }
    return out;
  },

  // Brings a scroller's area into the window and resets the scroller; returns the area's window position.
  prepareScroller(index) {
    const e = document.querySelector('[data-sc-scroller="' + index + '"]');
    if (!e) return null;
    e.scrollLeft = 0;
    e.scrollIntoView({ block: 'center' });
    const area = this.swipeAreaOf(e);
    const r = area.getBoundingClientRect(),
      vw = document.documentElement.clientWidth;
    return {
      left: Math.max(r.left, 0),
      right: Math.min(r.right, vw),
      top: Math.max(r.top, 0),
      bottom: Math.min(r.bottom, window.innerHeight),
    };
  },

  scrollerLeft(index) {
    const e = document.querySelector('[data-sc-scroller="' + index + '"]');
    return e ? e.scrollLeft : 0;
  },
});
