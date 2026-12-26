// Keyboard focus, hover contrast, forced-colors boundaries, and motion.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Performance numbers gathered since the page began.
  perf() {
    return { cls: window.__scCls || 0 };
  },

  toggles() {
    return [...document.querySelectorAll('[aria-pressed], [aria-checked]')]
      .filter(
        (e) =>
          this.visible(e) &&
          e.hasAttribute('data-control') &&
          !e.closest('[data-estop], [data-check-skip], [role=radiogroup]') &&
          e.getAttribute('role') !== 'radio',
      )
      .map((e) => e.getAttribute('data-control'))
      .slice(0, 15);
  },

  // [motion]: animations that never stop.
  motion() {
    // When a progress bar has no value, the browser animates it. `getAnimations` does not list that animation.
    const bars = [...document.querySelectorAll('progress:not([value])')]
      .filter((e) => this.visible(e) && getComputedStyle(e).appearance !== 'none')
      .map((e) => ['motion', 'progress bar moves with reduced motion requested: ' + this.name(e)]);
    const endless = document
      .getAnimations()
      .filter((a) => a.playState === 'running' && a.effect && a.effect.getComputedTiming().iterations === Infinity)
      .map((a) => [
        'motion',
        'endless animation with reduced motion requested: ' +
          (a.effect.target ? this.name(a.effect.target) : '?') +
          ' ' +
          (a.animationName || a.id || ''),
      ]);
    return bars.concat(endless);
  },

  // [forced-colors]: controls with no border or outline of their own.
  boundaries() {
    const out = [];
    for (const e of this.showing(this.CONTROL_SELECTOR)) {
      if (e.closest('svg, [aria-hidden="true"]') || e.parentElement.closest(this.CONTROL_SELECTOR)) continue;
      if (this.hasBuiltInLook(e) || (e.tagName === 'A' && getComputedStyle(e).display === 'inline')) continue;
      const c = getComputedStyle(e);
      const b = ['Top', 'Right', 'Bottom', 'Left'].some(
        (s) => parseFloat(c['border' + s + 'Width']) >= 1 && c['border' + s + 'Style'] !== 'none',
      );
      if (!b && !(c.outlineStyle !== 'none' && parseFloat(c.outlineWidth) >= 1))
        out.push(['forced-colors', 'no visible boundary in forced colors: ' + this.label(e)]);
    }
    return out;
  },

  // The look of a control, for the [focus] check.
  styleSig(e) {
    const c = getComputedStyle(e);
    return [
      c.outlineStyle,
      c.outlineWidth,
      c.outlineColor,
      c.boxShadow,
      c.borderTopColor,
      c.borderTopWidth,
      c.backgroundColor,
      c.textDecorationLine,
    ].join('|');
  },

  // Radio groups: [selected id, an unselected id] for each, to compare how the chosen one is drawn.
  choicePairs() {
    const out = [];
    for (const group of this.showing('[role=radiogroup]')) {
      const radios = [...group.querySelectorAll('[role=radio][data-control]')].filter((e) => this.visible(e));
      const chosen = radios.find((e) => e.getAttribute('aria-checked') === 'true');
      const other = radios.find((e) => e.getAttribute('aria-checked') !== 'true');
      if (chosen && other) out.push([chosen.getAttribute('data-control'), other.getAttribute('data-control')]);
    }
    return out;
  },

  // True if the chosen radio of a pair is drawn the same as the unchosen one (so the choice shows nowhere).
  choiceLooksSame([chosen, other]) {
    const sig = (id) => {
      const e = this.showing('[data-control="' + id + '"]')[0];
      const c = getComputedStyle(e);
      return [this.styleSig(e), c.color, c.fontWeight, c.borderTopStyle].join('|');
    };
    return sig(chosen) === sig(other);
  },

  focusables() {
    return [...document.querySelectorAll(this.CONTROL_SELECTOR)].filter(
      (e) => this.visible(e) && !e.disabled && e.tabIndex >= 0,
    );
  },

  // True if a link goes to the main content of the view now showing. Each view may have a `main` element, and a
  // link to a hidden one opens another view.
  isSkipLink(e) {
    const href = e.getAttribute('href') || '';
    const target = href.startsWith('#') && document.getElementById(href.slice(1));
    return !!target && target.matches('main, [role=main]') && this.visible(target);
  },

  // The control that the first Tab press reaches. It may be hidden until then.
  firstControl() {
    return [...document.querySelectorAll(this.CONTROL_SELECTOR)].find(
      (e) => e.tabIndex >= 0 && !e.disabled && e.checkVisibility({ visibilityProperty: true }),
    );
  },

  // [skip-link]: when controls come before the main content, the first control is a link that jumps past them.
  skipLinkProblems() {
    const first = this.firstControl();
    if (!first || first.closest('main, [role=main]') || this.isSkipLink(first)) return [];
    return [['skip-link', 'the first control is not a link to the main content: ' + this.label(first)]];
  },

  // Puts focus on the skip link. Returns false if the page has no skip link.
  focusSkipLink() {
    const first = this.firstControl();
    if (!first || !this.isSkipLink(first)) return false;
    first.focus();
    return true;
  },

  // [skip-link]: once it has focus, the skip link is in view with nothing over it.
  focusedSkipLinkProblems() {
    const link = document.activeElement;
    const over = this.coveredBy(link);
    const inView = this.shown(link) && this.visiblePart(link);
    link.blur();
    if (!inView) return [['skip-link', 'the skip link is out of view when it has focus: ' + this.label(link)]];
    return over ? [['skip-link', 'the skip link is under ' + over + ' when it has focus: ' + this.label(link)]] : [];
  },

  // Finds what covers the middle of an element and returns its name. If only
  // part of the element is in view, the check uses the middle of that part.
  // Returns '' if nothing covers that point or if the element is scrolled out
  // of sight.
  coveredBy(e) {
    const part = this.visiblePart(e);
    if (!part) return '';
    const hit = document.elementFromPoint((part.left + part.right) / 2, (part.top + part.bottom) / 2);
    if (!hit) return 'nothing';
    return hit === e || e.contains(hit) || hit.contains(e) ? '' : this.name(hit);
  },

  // Remember each control's unfocused look.
  focusBaseline() {
    window.__scSeen = new Set();
    window.__scBase = new Map(this.focusables().map((e) => [e, this.styleSig(e)]));
    return window.__scBase.size;
  },

  // Controls the Tab key never reached.
  focusMissed() {
    return [...window.__scBase.keys()]
      .filter((e) => !window.__scSeen.has(e) && this.visible(e))
      .map((e) => this.label(e));
  },

  // Returns true when Tab went past the last control. The focus is then outside
  // the page.
  focusLeftPage() {
    return !document.activeElement || document.activeElement === document.body;
  },

  // After a Tab press: does the focused control look different?
  focusNow() {
    const e = document.activeElement;
    if (!e || e === document.body || !window.__scBase || !window.__scBase.has(e)) return null;
    (window.__scSeen = window.__scSeen || new Set()).add(e);
    const same = window.__scBase.get(e) === this.styleSig(e);
    const r = e.getBoundingClientRect();
    // If a list scrolls while Tab moves down it, the focus can seem to jump up
    // in the window. To prevent that, this function adds up how far the
    // window and each container around the control have scrolled. It adds that
    // distance to the position of the control.
    let scrolledY = window.scrollY,
      scrolledX = window.scrollX;
    for (let a = e.parentElement; a; a = a.parentElement) {
      scrolledY += a.scrollTop;
      scrolledX += a.scrollLeft;
    }
    const by = this.coveredBy(e);
    return {
      same,
      covered: by !== '',
      by,
      label: this.label(e),
      id: e.getAttribute('data-control') || '',
      top: r.top + scrolledY,
      left: r.left + scrolledX,
      right: r.right + scrolledX,
      spatial: !!e.closest('[data-keyboard-spatial]:not([data-keyboard-spatial=""])'),
      region: (() => {
        const g = e.closest(
          'main, nav, header, footer, aside, [role=region], [role=navigation], [role=banner], [role=complementary]',
        );
        return g ? this.name(g) : '';
      })(),
    };
  },

  // Text contrast inside one control (for hover).
  contrastIn(id) {
    const root = [...document.querySelectorAll('[data-control="' + id + '"]')].find((x) => this.visible(x));
    if (!root) return [];
    const out = [];
    for (const e of [root, ...root.querySelectorAll('*')]) {
      if (!this.ownText(e) || !this.visible(e) || e.closest('svg')) continue;
      const found = this.contrastOf(e, false); // the hover pass runs in the light theme only, so AA applies
      if (found && found.ratio < found.need)
        out.push([
          'hover-selected',
          'hovered: ' + found.ratio.toFixed(2) + ':1 (needs ' + found.need + '): ' + this.label(e),
        ]);
    }
    return out;
  },
});
