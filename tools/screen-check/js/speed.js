// What the speed check measures in the page. This file is one JavaScript object literal.
({
  // Waits until the loading screen is gone and the page shows some text. The page must also stay the same for 100ms.
  // The result is the time of the last change, in milliseconds since navigation. Changes inside data-live are
  // ignored, because a clock there never stops changing. If the wait takes longer than `limit` ms, the result is
  // `limit`.
  settled(limit) {
    return new Promise((done) => {
      let last = performance.getEntriesByType('navigation')[0].loadEventEnd || performance.now();
      new MutationObserver((records) => {
        const real = records.some(
          (r) => !(r.target.closest ? r.target : r.target.parentElement).closest('[data-live]'),
        );
        if (real) last = performance.now();
      }).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
      const busy = () => [...document.querySelectorAll('[aria-busy="true"]')].some((e) => e.checkVisibility());
      const tick = () =>
        performance.now() - last > 100 && document.body.innerText.trim() && !busy()
          ? done(last)
          : performance.now() > limit
            ? done(limit)
            : requestAnimationFrame(tick);
      tick();
    });
  },

  // Scrolls the page the way a fling does. The page moves a little in every
  // frame. The scroll starts fast and slows down over about a second and a
  // half. The function records the time between frames and the longest task. It
  // returns [longest task, [frame times]].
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

  // Waits until the page has finished what a tap started and has drawn two
  // frames. If the main thread is busy, this takes longer. The function then
  // gives the web-vitals observer a moment to report the interaction.
  afterTap() {
    return new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done, 150))));
  },
});
