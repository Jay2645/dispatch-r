// What looks clickable, tap spacing, and empty space.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // [tap-spacing]: neighboring controls need 8px between them. The check skips
  // items of one menu or one list. Large items need no gap, and [touch-target]
  // finds the small ones.
  //
  // Controls can be close together when they are in different bars or in the
  // same group. A group is an element with data-tap-ok or a role such as
  // "toolbar".
  tapSpacingProblems() {
    const out = [];
    const menuItem = '.mi, [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox]';
    const group = menuItem + ', [role=group], [role=tablist], [role=radiogroup], [role=toolbar], [data-tap-ok]';
    const sameList = (a, b) => {
      if (a.tagName !== b.tagName || a.className !== b.className) return false;
      const pa = a.parentElement,
        pb = b.parentElement;
      return pa === pb || (pa && pb && pa.parentElement === pb.parentElement);
    };
    const controls = this.showing(this.CONTROL_SELECTOR)
      .filter((e) => !e.closest('svg, [aria-hidden="true"]'))
      .map((e) => ({ e, r: e.getBoundingClientRect() }));
    for (let i = 0; i < controls.length; i++)
      for (let j = i + 1; j < controls.length; j++) {
        const a = controls[i],
          b = controls[j];
        if (a.e.contains(b.e) || b.e.contains(a.e) || this.barOf(a.e) !== this.barOf(b.e)) continue;
        const gx = Math.max(a.r.left - b.r.right, b.r.left - a.r.right),
          gy = Math.max(a.r.top - b.r.bottom, b.r.top - a.r.bottom);
        const gap = Math.max(gx, gy);
        const apart = gap >= 8 || (gx < 0 && gy >= 8) || (gy < 0 && gx >= 8);
        const touchingOrOverlapping = gap < 0.5 || (gx < 0 && gy < 0); // overlap is [overlap]'s business
        if (apart || touchingOrOverlapping || sameList(a.e, b.e)) continue;
        if (a.e.matches(menuItem) && b.e.matches(menuItem)) continue;
        const g = a.e.closest(group);
        if (g && g === b.e.closest(group)) continue;
        out.push([
          'tap-spacing',
          'controls ' +
            Math.round(Math.max(gap, 0)) +
            'px apart (need 8): ' +
            this.label(a.e) +
            ' and ' +
            this.label(b.e),
        ]);
      }
    return out;
  },

  // The look of a piece of text or a control, to tell plain text from a control.
  styleKey(c) {
    return [
      c.fontFamily,
      c.fontSize,
      c.fontWeight,
      c.color,
      c.backgroundColor,
      c.borderTopWidth + c.borderTopStyle + c.borderTopColor,
      c.textDecorationLine,
    ].join('|');
  },

  // Styles of the plain text on each painted surface.
  plainTextStyles() {
    const byPlace = new Map();
    for (const t of this.textElements()) {
      if (t.closest(this.CONTROL_SELECTOR + ', svg')) continue;
      const place = this.paintedAncestor(t);
      if (!byPlace.has(place)) byPlace.set(place, new Set());
      byPlace.get(place).add(this.styleKey(getComputedStyle(t)));
    }
    return byPlace;
  },

  // True if a radio button, checkbox, or slider has the browser's built-in look.
  hasBuiltInLook(e) {
    return (
      e.matches('input[type=radio], input[type=checkbox], input[type=range]') &&
      getComputedStyle(e).appearance !== 'none'
    );
  },

  // What makes a control stand out from the surface it is on.
  standOut(e, c, surface) {
    const sides = ['Top', 'Right', 'Bottom', 'Left'].filter(
      (s) => parseFloat(c['border' + s + 'Width']) >= 1 && c['border' + s + 'Style'] !== 'none',
    );
    const fill = this.over(this.rgba(c.backgroundColor), surface);
    const shadow = c.boxShadow.replace(/^rgba?\([^)]*\)\s*/, '');
    const pseudoContent = ['::after', '::before'].some((p) => {
      const k = getComputedStyle(e, p).content;
      return k && k !== 'none' && k !== 'normal' && k !== '""';
    });
    return {
      border: sides.some(
        (s) => this.ratioBetween(this.over(this.rgba(c['border' + s + 'Color']), surface), surface) >= 3,
      ),
      fill: c.backgroundImage !== 'none' || this.ratioBetween(fill, surface) >= 1.3,
      raised: c.boxShadow !== 'none' && !/^inset/.test(shadow),
      underline: /underline/.test(c.textDecorationLine),
      // Softer signs, enough for rows of a list or links in a bar.
      soft:
        sides.length > 0 ||
        c.backgroundImage !== 'none' ||
        this.ratioBetween(fill, surface) >= 1.08 ||
        !!e.querySelector('svg') ||
        /[›>▸▶❯→]/.test(e.textContent) ||
        pseudoContent,
    };
  },

  // A row of a list or menu, or a link in a bar: judged by the softer rule.
  isRowOrBarItem(e) {
    const inList =
      e.matches('.mi, [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox]') ||
      !!e.closest('ul, ol, [role=list], [role=menu], [role=listbox], [role=tree], table');
    const manyAlike =
      e.parentElement &&
      [...e.parentElement.children].filter((x) => x.className === e.className && x.tagName === e.tagName).length >= 3;
    return inList || manyAlike || !!e.closest('nav, [role=tablist], [role=toolbar], [data-chrome], [data-topbar]');
  },

  // Returns the cursor style that the browser itself gives to a link. Most browsers report `pointer`. WebKit
  // (https://webkit.org/) reports `auto`, but still shows a pointer over the link.
  builtInLinkCursor() {
    const link = document.createElement('a');
    link.href = '#';
    link.style.setProperty('cursor', 'revert', 'important');
    document.documentElement.append(link);
    const { cursor } = getComputedStyle(link);
    link.remove();
    return cursor;
  },

  // [affordance]: a control must not look like plain text on its surface. If
  // the device has a mouse, the control also shows a pointer cursor.
  affordanceProblems(phone) {
    const out = [],
      plainStyles = this.plainTextStyles(),
      linkCursor = this.builtInLinkCursor();
    for (const e of document.querySelectorAll(this.CONTROL_SELECTOR)) {
      if (
        !this.visible(e) ||
        this.hasBuiltInLook(e) ||
        e.closest('svg, [data-affordance-ok], [aria-hidden="true"]') ||
        e.parentElement.closest(this.CONTROL_SELECTOR)
      )
        continue;
      const c = getComputedStyle(e),
        field = e.matches('input, select, textarea');
      const place = this.paintedAncestor(e.parentElement) || document.documentElement;
      const surface = this.background(place);
      if (!surface) continue;
      const s = this.standOut(e, c, surface),
        soft = this.isRowOrBarItem(e) && s.soft;
      const looksLikeText = !field && (plainStyles.get(place) || new Set()).has(this.styleKey(c));
      if (!(s.border || s.fill || s.raised || s.underline || soft) || (looksLikeText && !soft))
        out.push(['affordance', this.label(e) + ' looks like plain text']);
      else if (
        !phone &&
        !field &&
        c.cursor !== 'pointer' &&
        !(e.matches('a[href]') && c.cursor === linkCursor) &&
        !e.disabled
      )
        out.push(['affordance', this.label(e) + ' has no pointer cursor']);
    }
    return out;
  },

  // True if nothing visible is inside the element (no text, picture, or control).
  isBlank(e) {
    if (e.textContent.trim() || e.matches(this.CONTROL_SELECTOR)) return false;
    return !e.querySelector('img, svg, canvas, video, input, select, textarea, ' + this.CONTROL_SELECTOR);
  },

  // [empty-space]: a box in the main column that is blank, unpainted, and 80px or taller.
  emptySpaceProblems() {
    const out = [],
      main = document.querySelector('main, [role=main]');
    if (!main) return out;
    for (const e of main.querySelectorAll('*')) {
      // Table cells are left out: an empty data cell is a legitimate cell.
      if (e.matches('td, th') || e.closest('svg, [aria-hidden="true"]') || !this.visible(e)) continue;
      const r = e.getBoundingClientRect();
      if (r.height < 80 || r.width < 40 || !this.isBlank(e)) continue;
      const c = getComputedStyle(e);
      if (c.backgroundImage !== 'none' || this.rgba(c.backgroundColor)[3] > 0.05 || c.borderTopWidth !== '0px')
        continue;
      if ([...e.children].some((x) => this.visible(x) && x.getBoundingClientRect().height >= 40)) continue;
      out.push(['empty-space', Math.round(r.height) + 'px tall with nothing in it: ' + this.name(e)]);
    }
    return out;
  },
});
