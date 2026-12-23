// Facts about the page, read for checks that compare views, looks, and modules.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // The addresses of the views that this view links to. A skip link is left out, because it stays on the same view.
  links() {
    const links = [...document.querySelectorAll('a[href^="#"]')].filter((a) => !this.isSkipLink(a));
    return [...new Set(links.map((a) => a.getAttribute('href')).filter((h) => h.length > 1))];
  },

  modules() {
    return [...new Set([...document.querySelectorAll('[data-module]')].map((e) => e.getAttribute('data-module')))];
  },

  // Finds the visible controls. The result has their IDs and a list of the
  // controls with no ID.
  controls() {
    const ids = new Set(),
      missing = [];
    for (const e of document.querySelectorAll(this.CONTROL_SELECTOR)) {
      if (!this.visible(e)) continue;
      const own = e.closest('[data-control]');
      if (own) ids.add(own.getAttribute('data-control'));
      else missing.push(this.label(e));
    }
    return { ids: [...ids].sort(), missing: [...new Set(missing)] };
  },

  looksDeclared() {
    const e = document.querySelector('[data-looks]');
    return e ? e.getAttribute('data-looks').split(/\s+/).filter(Boolean) : [];
  },

  isDisplay() {
    return !!document.querySelector('[data-display]');
  },

  // Names of data-entity elements: [["type:id", name], ...].
  entities() {
    return [...document.querySelectorAll('[data-entity]')]
      .filter((e) => this.visible(e))
      .map((e) => [e.getAttribute('data-entity'), e.getAttribute('data-name') || this.text(e, 80)]);
  },

  // The look of each data-value element: {type: [signature, ...]}.
  valueStyles() {
    const out = {};
    for (const e of document.querySelectorAll('[data-value]')) {
      if (!this.visible(e)) continue;
      const c = getComputedStyle(e);
      // Every road number should have the same font, weight, colors, and border style. Size and
      // spacing are left out because they can change from place to place.
      const sig = [c.fontFamily, c.fontWeight, c.color, c.backgroundColor, c.borderTopStyle, c.borderTopColor].join(
        ' | ',
      );
      (out[e.getAttribute('data-value')] = out[e.getAttribute('data-value')] || []).push(sig);
    }
    return out;
  },

  // [component-style]: the look of each data-component element.
  components() {
    const px = (v) => parseFloat(v) || 0;
    return [...document.querySelectorAll('[data-component]')]
      .filter((e) => this.visible(e))
      .map((e) => {
        const c = getComputedStyle(e);
        const surface = (e.closest('[data-surface]') || { getAttribute: () => '' }).getAttribute('data-surface');
        const state = e.matches('[disabled], [aria-disabled="true"]')
          ? 'disabled'
          : e.matches(
                '[aria-current]:not([aria-current="false"]), [aria-selected="true"], [aria-pressed="true"], [aria-checked="true"]',
              )
            ? 'selected'
            : 'default';
        return [
          e.getAttribute('data-component') + ':' + state + (surface ? '@' + surface : ''),
          {
            fontFamily: c.fontFamily,
            fontSize: px(c.fontSize),
            fontWeight: c.fontWeight,
            color: c.color,
            backgroundColor: c.backgroundColor,
            borderStyle: c.borderTopStyle,
            borderColor: c.borderTopColor,
            borderWidth: px(c.borderTopWidth),
            borderRadius: px(c.borderTopLeftRadius),
            paddingTop: px(c.paddingTop),
            paddingRight: px(c.paddingRight),
            paddingBottom: px(c.paddingBottom),
            paddingLeft: px(c.paddingLeft),
          },
          this.label(e),
        ];
      });
  },

  // Elements marked data-state: [[index, name]] with a handle attribute set.
  states() {
    const els = [...document.querySelectorAll('[data-state]')].filter((e) => this.visible(e)).slice(0, 24);
    els.forEach((e, i) => e.setAttribute('data-sc-i', i));
    return els.map((e, i) => [i, e.getAttribute('data-state'), e.tagName, this.text(e, 40)]);
  },

  // [order]: the top edge of each data-region, in document order of the list given.
  regionTops(ids) {
    return ids.map((id) => {
      const e = [...document.querySelectorAll('[data-region="' + id + '"]')].find((x) => this.visible(x));
      return [id, e ? e.getBoundingClientRect().top + window.scrollY : null];
    });
  },

  // The jobs in the navigation (groups marked data-nav-level="job"): [text, disabled, icon], where the
  // icon is a short signature of its drawing (or picture).
  jobNav() {
    return this.showing('[data-nav-level="job"]').flatMap((group) =>
      [...group.querySelectorAll('a, button, [role=link], [role=tab]')]
        .filter((i) => this.visible(i))
        .map((i) => [this.text(i, 30), i.matches('[disabled], [aria-disabled="true"]'), this.iconOf(i)]),
    );
  },

  // A short signature of the icon in a control: its drawing's markup, or its picture's address.
  iconOf(e) {
    const svg = e.querySelector('svg'),
      img = e.querySelector('img');
    if (svg) return svg.innerHTML.replace(/\s+/g, ' ').slice(0, 160);
    return img ? img.getAttribute('src') || '' : '';
  },

  // [nav-once]: destinations shown in more than one navigation group of the same
  // level (data-nav-level, such as job and view; no level means one level).
  navDuplicates() {
    const groups = [...document.querySelectorAll('nav, [role=navigation], [role=tablist], [data-nav]')].filter(
      (g) => this.visible(g) && !g.closest('[data-nav-ok]'),
    );
    const where = new Map();
    groups.forEach((g) => {
      const dests = new Set(
        [...g.querySelectorAll('a[href], [data-view], [data-nav-target]')]
          .filter((a) => this.visible(a))
          .map(
            (a) =>
              a.getAttribute('data-view') ||
              a.getAttribute('data-nav-target') ||
              (a.getAttribute('href') || '').replace(/^.*#/, '#'),
          ),
      );
      for (const d of dests) {
        const key = (g.getAttribute('data-nav-level') || '') + '|' + d;
        if (!where.has(key)) where.set(key, []);
        where.get(key).push(this.name(g));
      }
    });
    return [...where]
      .filter(([key, gs]) => key.split('|')[1] && gs.length > 1)
      .map(([key, gs]) => [
        'nav-once',
        key.split('|')[1] + ' appears in ' + gs.length + ' navigation groups showing at once: ' + gs.join(', '),
      ]);
  },

  // [units]: text that uses the wrong system. system: 'in' or 'cm'.
  units(system) {
    // Inches only in a measuring form ("3 in.", "3 inches", 3″), so "3 in yard" is not read as a length.
    const imperial = /\b\d+(\.\d+)?\s?(?:(?:inch(?:es)?|ft|feet|foot|mi|miles?)\b|in\.|″)/i,
      metric = /\b\d+(\.\d+)?\s?(mm|cm|km)\b/i;
    const out = [];
    for (const e of this.textElements()) {
      const t = this.ownText(e);
      if (system === 'in' && metric.test(t))
        out.push(['units', 'metric value with inches chosen: "' + t.slice(0, 40) + '"']);
      if (system === 'cm' && imperial.test(t))
        out.push(['units', 'inch value with centimeters chosen: "' + t.slice(0, 40) + '"']);
    }
    return out;
  },

  // [module-off]: finds the parts of a module that still show after a person
  // turns the module off.
  moduleLeft(name) {
    return [...document.querySelectorAll('[data-module="' + name + '"]')]
      .filter((e) => this.visible(e))
      .map((e) => ['module-off', 'module ' + name + ' still showing: ' + this.name(e)]);
  },

  // [module-off]: finds the empty boxes on the page. The check compares them
  // before and after a module is turned off.
  emptyBoxes() {
    const path = (e) => {
      const p = [];
      for (let x = e; x && x !== document.body && p.length < 4; x = x.parentElement) p.push(this.name(x));
      return p.join('<');
    };
    return [...document.body.querySelectorAll('*')]
      .filter((e) => {
        if (e.closest('svg, [aria-hidden="true"]') || !this.visible(e)) return false;
        const r = e.getBoundingClientRect();
        if (r.height < 24 || r.width < 24 || e.textContent.trim()) return false;
        if (e.matches(this.CONTROL_SELECTOR) || e.querySelector('img, svg, canvas, video, ' + this.CONTROL_SELECTOR))
          return false;
        return ![...e.children].some((c) => this.visible(c) && c.getBoundingClientRect().height >= 24);
      })
      .map(path);
  },
});
