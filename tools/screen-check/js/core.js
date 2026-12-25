// Basics shared by every check: selectors, naming, visibility, colors.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Controls, for the touch, name, and parity checks.
  CONTROL_SELECTOR:
    'button, a[href], input:not([type=hidden]), select, textarea, summary, ' +
    '[role=button], [role=link], [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox], ' +
    '[role=switch], [role=tab], [role=checkbox], [role=radio], [role=slider]',

  // Returns true if the page is showing a loading screen. The page marks its loading screen with `aria-busy`. If the
  // marked element is empty and has no height, the function still returns true. If the marked element has
  // `display: contents`, the function measures what is inside it.
  loading(root = document) {
    const shows = (mark) => {
      if (getComputedStyle(mark).display !== 'contents') return mark.checkVisibility({ visibilityProperty: true });
      const inside = document.createRange();
      inside.selectNodeContents(mark);
      return inside.getClientRects().length > 0 && getComputedStyle(mark).visibility !== 'hidden';
    };
    return (
      [...root.querySelectorAll('[aria-busy="true"]')].some(shows) ||
      [...root.querySelectorAll('*')].some((e) => e.shadowRoot && this.loading(e.shadowRoot))
    );
  },

  name(e) {
    const cls =
      typeof e.className === 'string' && e.className.trim()
        ? '.' + e.className.trim().split(/\s+/).slice(0, 2).join('.')
        : '';
    return (e.id ? '#' + e.id : e.tagName.toLowerCase()) + cls;
  },

  text(e, n) {
    return (e.textContent || '')
      .trim()
      .replace(/\s+/g, ' ')
      .slice(0, n || 30);
  },

  label(e) {
    return this.name(e) + ' "' + (this.text(e) || e.getAttribute('aria-label') || '') + '"';
  },

  visible(e) {
    const r = e.getBoundingClientRect(),
      c = getComputedStyle(e);
    return r.width > 0 && r.height > 0 && c.visibility !== 'hidden' && c.display !== 'none' && +c.opacity !== 0;
  },

  ownText(e) {
    return [...e.childNodes]
      .filter((n) => n.nodeType === 3)
      .map((n) => n.textContent)
      .join(' ')
      .trim()
      .replace(/\s+/g, ' ');
  },

  // True if the style clips a box to nothing. Nothing inside such a box can be seen.
  clippedAway(c) {
    return this.emptyRect(c) || this.emptyInset(c.clipPath);
  },

  // True if `clip` leaves no part of the box. `clip` works only on a box that is placed out of the flow.
  emptyRect(c) {
    const rect = /^rect\((.*)\)$/.exec(c.clip);
    if (!rect || (c.position !== 'absolute' && c.position !== 'fixed')) return false;
    const [top, right, bottom, left] = rect[1].split(', ').map(parseFloat);
    return bottom <= top || right <= left;
  },

  // True if an `inset` path leaves no part of the box. If the insets of two opposite sides add up to the whole box, or
  // to more, nothing is left.
  emptyInset(path) {
    const inset = /^inset\(([^()]*?)( round [^()]*)?\)$/.exec(path);
    if (!inset) return false;
    // A side that is left out equals the side across from it. If the right side is left out, it equals the top.
    const [top, right = top, bottom = top, left = right] = inset[1].split(' ');
    const share = (side) => (side.endsWith('%') ? parseFloat(side) : 0);
    return share(top) + share(bottom) >= 100 || share(left) + share(right) >= 100;
  },

  // True if nothing inside the box can be seen: the box is clipped to nothing, or it is a placed box of 1px by 1px
  // that cuts its contents off. A box that is not placed does not cut off a placed child, so it is not counted. A box
  // that is only flat is not counted either, so that the text that it cuts off is reported.
  hidesContents(e) {
    const c = getComputedStyle(e);
    if (this.clippedAway(c)) return true;
    if (c.position === 'static' || c.overflow === 'visible' || c.display === 'contents') return false;
    const box = e.getBoundingClientRect();
    return box.width <= 1 && box.height <= 1;
  },

  // A box nobody sees: fully transparent, or clipped to nothing (the "visually hidden" pattern).
  boxHidden(e) {
    const c = getComputedStyle(e),
      r = e.getBoundingClientRect();
    return +c.opacity === 0 || this.clippedAway(c) || ((r.width <= 2 || r.height <= 2) && c.overflow !== 'visible');
  },

  // True if a person can see the element. The result is false for an element
  // that is 2px wide or less. The result is also false if CSS hides the element
  // or anything around it (see `visible` and `boxHidden`). The function saves
  // each answer from `boxHidden` in the Map `memo`. A caller that makes many
  // calls passes the same Map each time.
  shown(e, memo = new Map()) {
    if (!this.visible(e) || e.getBoundingClientRect().width <= 2) return false;
    for (let a = e; a && a !== document.documentElement; a = a.parentElement) {
      if (!memo.has(a)) memo.set(a, this.boxHidden(a));
      if (memo.get(a)) return false;
    }
    return true;
  },

  // Elements that hold text of their own, showing, outside drawings. Text hidden from screen readers
  // (aria-hidden) is still read by eye, so it is included.
  textElements() {
    const memo = new Map();
    const clipped = (e) => {
      if (!e) return false;
      if (!memo.has(e)) memo.set(e, this.hidesContents(e) || clipped(e.parentElement));
      return memo.get(e);
    };
    return [...document.body.querySelectorAll('*')].filter((e) => {
      if (!this.ownText(e) || e.closest('svg, script, style')) return false;
      return this.visible(e) && e.getBoundingClientRect().width > 2 && !clipped(e);
    });
  },

  // Colors.
  rgba(css) {
    if (!this._cv) {
      this._cv = document.createElement('canvas');
      this._cv.width = this._cv.height = 1;
      this._cx = this._cv.getContext('2d', { willReadFrequently: true });
      this._cc = {};
    }
    if (this._cc[css]) return this._cc[css];
    const x = this._cx;
    x.clearRect(0, 0, 1, 1);
    x.fillStyle = '#000';
    x.fillStyle = css;
    x.fillRect(0, 0, 1, 1);
    const d = x.getImageData(0, 0, 1, 1).data;
    return (this._cc[css] = [d[0], d[1], d[2], d[3] / 255]);
  },

  over(top, under) {
    const a = top[3];
    return [0, 1, 2].map((i) => top[i] * a + under[i] * (1 - a)).concat([1]);
  },

  lum(c) {
    const f = (v) => {
      v /= 255;
      return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4);
    };
    return 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]);
  },

  // Returns true if the page has no background color or picture. The browser then picks the color, and in dark mode it
  // picks a dark color.
  hasDefaultBackground() {
    return [document.documentElement, document.body].every((e) => {
      const c = getComputedStyle(e);
      return c.backgroundImage === 'none' && this.rgba(c.backgroundColor)[3] === 0;
    });
  },

  // Finds the browser's default background color for the current light or dark mode. The function adds an element with
  // that background to the page, and returns the color of that element. Drawing the color on a canvas does not work in
  // dark mode, because a canvas always uses the light color.
  defaultBackground() {
    if (this._defaultBackground) return this._defaultBackground;
    const probe = document.createElement('span');
    probe.style.backgroundColor = 'Canvas';
    document.documentElement.append(probe);
    this._defaultBackground = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return this._defaultBackground;
  },

  // The solid color behind an element, or null where an image or gradient
  // makes it unknowable and the element declares no data-bg.
  background(e) {
    const layers = [];
    for (let x = e; x; x = x.parentElement) {
      if (x.hasAttribute('data-bg')) {
        layers.push(this.rgba(x.getAttribute('data-bg')));
        layers.push([0, 0, 0, 1]);
        break;
      }
      const c = getComputedStyle(x);
      if (c.backgroundImage !== 'none') return null;
      const bg = this.rgba(c.backgroundColor);
      if (bg[3] > 0) layers.push(bg);
      if (bg[3] >= 0.99) break;
      if (x === document.documentElement) layers.push(this.rgba(this.defaultBackground()));
    }
    let acc = layers[layers.length - 1].slice(0, 3).concat([1]);
    for (let i = layers.length - 2; i >= 0; i--) acc = this.over(layers[i], acc);
    return acc;
  },

  // The nearest ancestor (or the element) with a painted background.
  paintedAncestor(e) {
    for (let x = e; x && x !== document.documentElement; x = x.parentElement) {
      const c = getComputedStyle(x);
      if (c.backgroundImage !== 'none' || this.rgba(c.backgroundColor)[3] > 0.05) return x;
    }
    return null;
  },

  visibleWords(e) {
    let s = '';
    const walk = (n) => {
      if (n.nodeType === 3) {
        s += n.textContent + ' ';
        return;
      }
      if (n.nodeType !== 1 || n.tagName === 'SVG' || n.tagName === 'svg' || n.getAttribute('aria-hidden') === 'true')
        return;
      if (!this.visible(n) && n !== e) return;
      n.childNodes.forEach(walk);
    };
    walk(e);
    if (e.tagName === 'INPUT' && /^(button|submit|reset)$/.test(e.type)) s += e.value;
    return s;
  },

  // The fixed or sticky element (a bar) that holds this element, if any.
  barOf(el) {
    for (let x = el; x && x !== document.body; x = x.parentElement)
      if (/^(fixed|sticky)$/.test(getComputedStyle(x).position)) return x;
    return null;
  },

  // Contrast of an element's text against what is behind it: {ratio, need}, or
  // null where an image or gradient makes the background unknowable.
  // aaa asks for the stricter high-contrast limits.
  contrastOf(e, aaa) {
    const bg = this.background(e);
    if (!bg) return null;
    const c = getComputedStyle(e),
      fs = parseFloat(c.fontSize);
    let opacity = 1;
    for (let x = e; x; x = x.parentElement) opacity *= +getComputedStyle(x).opacity;
    const ink = this.rgba(c.color);
    const fg = this.over([ink[0], ink[1], ink[2], ink[3] * opacity], bg);
    const l1 = this.lum(fg),
      l2 = this.lum(bg);
    const large = fs >= 24 || (fs >= 18.66 && +c.fontWeight >= 700);
    return {
      ratio: (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05),
      need: aaa ? (large ? 4.5 : 7) : large ? 3 : 4.5,
    };
  },

  // The contrast between two solid colors.
  ratioBetween(x, y) {
    const a = this.lum(x),
      b = this.lum(y);
    return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  },

  // Visible elements matching a selector.
  showing(selector) {
    return [...document.querySelectorAll(selector)].filter((x) => this.visible(x));
  },
});
