// Compares controls of the same type. These checks cover how their text is aligned and how on/off
// controls are drawn.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Finds how a control's text is aligned on the screen. The function compares
  // each line of text with the control's content box. Each line gets one of
  // these values:
  // - 'left': the line touches the left side and has space on the right.
  // - 'right': the line touches the right side and has space on the left.
  // - 'center': the gaps on both sides are equal.
  // - 'full': the text fills the line.
  // - 'other': anything else.
  // If a control has several lines, the result is the most common value other
  // than 'full'.
  visualAlignment(e) {
    const c = getComputedStyle(e),
      box = e.getBoundingClientRect(),
      range = document.createRange();
    const left = box.left + parseFloat(c.borderLeftWidth) + parseFloat(c.paddingLeft),
      right = box.right - parseFloat(c.borderRightWidth) - parseFloat(c.paddingRight);
    const counts = {};
    for (const n of [...e.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
      range.selectNodeContents(n);
      for (const r of range.getClientRects()) {
        const lg = r.left - left,
          rg = right - r.right;
        const tol = this.ALIGN_TOLERANCE,
          class_ =
            lg <= tol && rg <= tol
              ? 'full'
              : Math.abs(lg - rg) <= tol
                ? 'center'
                : lg <= tol
                  ? 'left'
                  : rg <= tol
                    ? 'right'
                    : 'other';
        counts[class_] = (counts[class_] || 0) + 1;
      }
    }
    const real = Object.entries(counts)
      .filter(([k]) => k !== 'full')
      .sort((a, b) => b[1] - a[1]);
    return real.length ? real[0][0] : counts.full ? 'full' : null;
  },

  // [align-consistent] finds neighboring controls of the same type that align their text differently.
  // Controls are the same type if they share a data-component, or a tag and classes. The fault often
  // comes from a flex button that sets both justify-content: flex-start and text-align: center. A short label
  // then sits on the left, and a wrapped label is centered. If the text fills the whole line, every
  // alignment looks the same, so the check skips that control.
  alignConsistentProblems() {
    const groups = new Map();
    for (const e of this.showing(this.CONTROL_SELECTOR)) {
      if (!e.parentElement || e.closest('svg')) continue;
      const type = e.getAttribute('data-component') || e.tagName + '.' + [...e.classList].sort().join('.');
      let box = e.parentElement;
      // Some list items and table cells hold only one control. Compare that
      // control with the controls in the other items or cells.
      while (box.children.length === 1 && box.parentElement && box.parentElement !== document.body)
        box = box.parentElement;
      const key = type + '|' + [...document.querySelectorAll('*')].indexOf(box);
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key).push(e);
    }
    const out = [];
    for (const members of groups.values()) {
      if (members.length < 2) continue;
      const classes = members.map((e) => [e, this.visualAlignment(e)]).filter(([, c]) => c && c !== 'full');
      const alignments = new Set(classes.map(([, c]) => c));
      if (alignments.size < 2) continue;
      const [first, second] = [classes[0], classes.find(([, c]) => c !== classes[0][1])];
      out.push([
        'align-consistent',
        this.label(first[0]) +
          ' is ' +
          first[1] +
          '-aligned, but ' +
          this.label(second[0]) +
          ' is ' +
          second[1] +
          '-aligned',
      ]);
    }
    return out;
  },

  // On/off controls: a switch, a checkbox, or a button with aria-pressed that is not one of a set of choices.
  onOffControls() {
    return this.showing(
      '[role=switch], input[type=checkbox], [role=checkbox], [aria-checked=true], [aria-checked=false], button[aria-pressed]',
    ).filter((e) => {
      if (/^(radio|menuitemradio|option|tab)$/.test(e.getAttribute('role') || '')) return false;
      // ticks that pick rows are not settings either (native checkboxes and role=checkbox)
      if (e.matches('input[type=checkbox], [role=checkbox]')) return false;
      // choices, not on/off settings: radio groups and filter chips
      if (e.closest('[role=radiogroup], [data-component="filter-chip"]')) return false;
      if (e.hasAttribute('aria-pressed') && e.tagName === 'BUTTON' && e.parentElement) {
        let box = e.parentElement;
        while (box.children.length === 1 && box.parentElement && box.parentElement !== document.body)
          box = box.parentElement; // a button alone in a list item belongs to the whole list
        const mates = box.querySelectorAll('button[aria-pressed]');
        return mates.length < 2; // a pressed button beside others is one choice of several (a filter chip)
      }
      return true;
    });
  },

  // Finds the box that a toggle belongs to. The box is the nearest element with
  // a data-component. If there is none, the box is the parent of the toggle.
  toggleHost(e) {
    return e.closest('[data-component]') || e.parentElement || e;
  },

  // [same-job-same-component]: all on/off controls use the same data-component. A control that looks different on
  // purpose has a data-variant. Every control needs role=switch, a visible name, and visible text for its
  // state, such as ON or OFF. The click pass clicks each control and checks that the state changes.
  sameJobProblems() {
    const out = [],
      toggles = this.onOffControls(),
      components = new Set();
    for (const e of toggles) {
      const host = e.closest('[data-component]');
      if (!host) out.push(['same-job-same-component', 'toggle without a data-component: ' + this.label(e)]);
      else components.add(host.getAttribute('data-component'));
      if (e.getAttribute('role') !== 'switch')
        out.push(['same-job-same-component', 'toggle is not role=switch: ' + this.label(e)]);
      const text = this.toggleText(e);
      if (!text.replace(/\b(on|off)\b/gi, '').trim() && !e.getAttribute('aria-label'))
        out.push(['same-job-same-component', 'toggle has no visible name: ' + this.label(e)]);
    }
    if (components.size > 1)
      out.push([
        'same-job-same-component',
        'on/off controls use different components: ' + [...components].sort().join(', '),
      ]);
    return out;
  },

  // Ids of the toggles with a control id.
  toggleControls() {
    return this.onOffControls()
      .filter((e) => this.mayPress(e))
      .map((e) => e.getAttribute('data-control'))
      .filter((id) => id);
  },

  // The words showing in the box of a toggle, such as "Track power ON".
  toggleText(e) {
    return (this.toggleHost(e).innerText || '').replace(/\s+/g, ' ').trim().slice(0, 80);
  },

  // A toggle's state, and the text it shows, so a flip can be seen in both.
  toggleState(control) {
    const e = this.showing('[data-control="' + control + '"]')[0];
    if (!e) return null;
    return {
      state: e.getAttribute('aria-checked') ?? e.getAttribute('aria-pressed') ?? String(e.checked),
      text: this.toggleText(e),
    };
  },
});
