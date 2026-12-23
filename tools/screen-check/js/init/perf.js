// Saves two numbers while a page runs. The first is the layout shift (CLS). The
// second is the slowest interaction (INP). The web-vitals library
// (https://github.com/GoogleChrome/web-vitals) measures both. This script runs
// after that library and before the scripts of the page.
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
