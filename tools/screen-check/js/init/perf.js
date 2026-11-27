// Runs before the page's own scripts, after the web-vitals script (which provides `webVitals`): keeps the page's
// layout shift (CLS) and its slowest interaction (INP) as the web-vitals library measures them.
/* global webVitals -- set by the web-vitals script, which runs first */
window.__scCls = 0;
window.__scInp = 0;
webVitals.onCLS(
  (metric) => {
    window.__scCls = metric.value;
  },
  { reportAllChanges: true },
);
webVitals.onINP(
  (metric) => {
    window.__scInp = metric.value;
  },
  { reportAllChanges: true },
);
