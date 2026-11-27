// What the speed check measures in the page. This file is one JavaScript object literal.
({
  // Resolves when nothing has changed in the page for 100ms (changes inside data-live, such as a clock, do not
  // count) with the time (since navigation) of the last change. After `limit` ms it gives up and gives the limit.
  settled(limit) {
    return new Promise((done) => {
      let last = performance.getEntriesByType('navigation')[0].loadEventEnd || performance.now();
      new MutationObserver((records) => {
        const real = records.some(
          (r) => !(r.target.closest ? r.target : r.target.parentElement).closest('[data-live]'),
        );
        if (real) last = performance.now();
      }).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
      const tick = () =>
        performance.now() - last > 100
          ? done(last)
          : performance.now() > limit
            ? done(limit)
            : requestAnimationFrame(tick);
      tick();
    });
  },

  // A fling: a fast start that slows down over about a second and a half, in a small scroll every frame,
  // while the time between frames and the longest task are recorded. Gives [longest task, [frame times]].
  async fling([start, decay, frames]) {
    let longest = 0;
    new PerformanceObserver((list) => {
      for (const e of list.getEntries()) longest = Math.max(longest, e.duration);
    }).observe({ type: 'longtask' });
    const times = [];
    let last = performance.now(),
      speed = start,
      down = 1;
    for (let i = 0; i < frames; i++) {
      await new Promise((r) => requestAnimationFrame(r));
      const now = performance.now();
      times.push(now - last);
      last = now;
      window.scrollBy(0, speed * down);
      speed *= decay;
      if (scrollY + innerHeight >= document.documentElement.scrollHeight - 2) down = -1;
      else if (scrollY <= 0) down = 1;
    }
    await new Promise((r) => setTimeout(r, 200));
    return [longest, times];
  },

  // Resolves once the page has finished what a tap started (it waits out a busy main thread) and drawn
  // two frames, plus a moment for the web-vitals observer to report the interaction.
  afterTap() {
    return new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done, 150))));
  },
});
