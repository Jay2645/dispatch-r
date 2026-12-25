// What the click pass needs: which controls to click, where, what changed, what opened.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // Ids of controls worth clicking, in page order.
  clickable() {
    const out = [];
    for (const e of document.querySelectorAll('[data-control]')) {
      if (!this.visible(e) || e.disabled || this.isChosen(e) || !this.mayPress(e)) continue;
      if (
        e.matches(
          'input[type=text], input[type=search], input[type=number], input[type=email], input[type=password], textarea, select',
        )
      )
        continue;
      if (e.tagName === 'A' && !(e.getAttribute('href') || '').startsWith('#')) continue;
      out.push(e.getAttribute('data-control'));
    }
    return [...new Set(out)];
  },

  // Ids of every control showing now.
  visibleControls() {
    return [
      ...new Set(
        [...document.querySelectorAll('[data-control]')]
          .filter((e) => this.visible(e))
          .map((e) => e.getAttribute('data-control')),
      ),
    ];
  },

  // A short text that identifies the state of the screen. The text has the
  // address, the IDs of the showing controls, and the showing headings. A `*`
  // follows the ID of each chosen control. Clicks that lead to the same state
  // give the same text, and that state is checked once.
  signature() {
    const ids = [...document.querySelectorAll('[data-control]')]
      .filter((e) => this.visible(e))
      .map((e) => e.getAttribute('data-control') + (this.isChosen(e) ? '*' : ''));
    const heads = [...document.querySelectorAll('h1, h2, h3, [role=dialog], [role=menu]')]
      .filter((e) => this.visible(e))
      .map((e) => (e.getAttribute('aria-label') || e.textContent).trim().slice(0, 40));
    return location.hash + '|' + ids.sort().join(',') + '|' + heads.join(',');
  },

  // Controls that open something: menus, pickers, things with data-opens, and
  // the first row of each list.
  openers() {
    const out = [];
    for (const e of document.querySelectorAll('[data-control]')) {
      if (!this.visible(e) || e.disabled || !this.mayPress(e)) continue;
      const hp = e.getAttribute('aria-haspopup');
      if ((hp && hp !== 'false') || e.getAttribute('aria-expanded') === 'false' || e.hasAttribute('data-opens'))
        out.push(e.getAttribute('data-control'));
    }
    for (const l of document.querySelectorAll('[data-list]')) {
      const row = (l.tagName === 'TABLE' ? [...l.querySelectorAll('tbody tr')] : [...l.children]).find((x) =>
        this.visible(x),
      );
      const c = row && (row.matches('[data-control]') ? row : row.querySelector('[data-control]'));
      if (c && !c.disabled) out.push(c.getAttribute('data-control'));
    }
    return [...new Set(out)];
  },

  // [home]: returns where the Home control is. If no Home control is showing, the result is null.
  home() {
    const e = [...document.querySelectorAll('[data-home]')].find((x) => this.visible(x));
    if (!e) return null;
    const r = e.getBoundingClientRect(),
      vw = document.documentElement.clientWidth,
      vh = window.innerHeight;
    const x = Math.min(Math.max(r.left + r.width / 2, 0), vw - 1),
      y = Math.min(Math.max(r.top + r.height / 2, 0), vh - 1);
    const hit = document.elementFromPoint(x, y);
    return {
      onScreen:
        r.left >= -0.5 &&
        r.top >= -0.5 &&
        r.right <= vw + 0.5 &&
        r.bottom <= vh + 0.5 &&
        !!hit &&
        (hit === e || e.contains(hit)),
      x,
      y,
    };
  },

  // True for a control that is already chosen (pressed, selected, checked, or current): clicking it
  // correctly changes nothing.
  isChosen(e) {
    const on = (a) => e.getAttribute(a) === 'true';
    return on('aria-pressed') || on('aria-selected') || on('aria-checked') || !!e.checked || this.isCurrent(e);
  },

  isPicked(selector) {
    const e = document.querySelector(selector);
    return !!e && this.isChosen(e);
  },

  // Lists the options that are picked for one setting. The list has the `data-setting` text of each picked option, such
  // as `dr-theme=dark`.
  pickedOptions(key) {
    const options = [...document.querySelectorAll(`[data-setting^="${key}="]`)];
    return options.filter((e) => this.isChosen(e)).map((e) => e.getAttribute('data-setting'));
  },

  isCurrent(e) {
    const current = e.getAttribute('aria-current');
    return !!current && current !== 'false';
  },

  // True while a CSS animation or transition is still running (not an endless one).
  animating() {
    return document
      .getAnimations()
      .some((a) => a.playState === 'running' && a.effect.getComputedTiming().iterations !== Infinity);
  },

  // Returns false for the emergency stop and for anything inside
  // data-check-skip. The tool must never press them.
  mayPress(e) {
    return !e.closest('[data-estop], [data-check-skip]');
  },

  // Returns the point to tap on a control. The selector picks the control. If the selector matches several controls,
  // the function uses the first match that a person can see and press. The function never uses a control marked
  // `data-check-skip`. The function skips the emergency stop unless `estop` is true.
  tapTarget(selector, estop = false) {
    const allowed = (x) => (estop ? !x.closest('[data-check-skip]') : this.mayPress(x));
    const e = this.showing(selector).find((x) => !x.disabled && allowed(x));
    if (!e) return null;
    e.scrollIntoView({ block: 'center', inline: 'center' });
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  },

  center(id) {
    // Several elements can share an ID. Prefer one that a person can still
    // choose.
    const shown = [...document.querySelectorAll('[data-control="' + id + '"]')].filter((x) => this.visible(x));
    const notCurrent = shown.find((x) => !this.isChosen(x) && !x.disabled);
    const e = notCurrent || shown[0];
    if (!e) return null;
    e.scrollIntoView({ block: 'center', inline: 'center' });
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  },

  // [replayed-animation]: remember when an interaction starts.
  markAnimations() {
    window.__scMark = document.timeline.currentTime;
  },

  // [replayed-animation]: runs after an interaction that did not change the
  // view. The check looks for animations and transitions that started after the
  // interaction. It skips those on the control itself, on the parts inside the
  // control, and on small elements such as a state indicator. If a page
  // rebuilds or restyles the view around the control, more animations start.
  // The check flags one of those animations if the animation is on an element
  // that holds the control. The check also flags those animations if together
  // they cover most of the window.
  replayedAnimationProblems(control) {
    const ctl = this.showing('[data-control="' + control + '"]')[0];
    if (!ctl) return [];
    const mark = window.__scMark || 0;
    const targets = new Set(
      document
        .getAnimations()
        .filter((a) => a.startTime !== null && a.startTime >= mark && a.effect && a.effect.target)
        .map((a) => a.effect.target)
        .filter((t) => t.isConnected && this.visible(t) && !ctl.contains(t)),
    );
    const big = [...targets].filter((t) => {
      const r = t.getBoundingClientRect();
      return r.width > this.INDICATOR_MAX || r.height > this.INDICATOR_MAX;
    });
    const holder = big.find((t) => t.contains(ctl));
    if (holder)
      return [['replayed-animation', 'an animation replays on ' + this.name(holder) + ', which holds ' + control]];
    const view = document.documentElement.clientWidth * window.innerHeight;
    const area = big.reduce((sum, t) => {
      const r = t.getBoundingClientRect();
      return sum + r.width * r.height;
    }, 0);
    return area >= view * this.REPLAY_VIEW_SHARE
      ? [['replayed-animation', 'animations replay across most of the view after ' + control]]
      : [];
  },

  // Ids of text fields that could be typed in.
  textFields() {
    return this.showing('input[data-control], textarea[data-control]')
      .filter(
        (e) => /^(text|search|email|tel|url|number)?$/.test(e.getAttribute('type') || '') || e.tagName === 'TEXTAREA',
      )
      .filter((e) => !e.disabled && !e.readOnly && this.mayPress(e))
      .map((e) => e.getAttribute('data-control'));
  },

  // After a character was typed: is the field still the focused element, with the caret after the text?
  typingState(control) {
    const e = this.showing('[data-control="' + control + '"]')[0];
    return e
      ? {
          focused: document.activeElement === e,
          caretAtEnd: e.selectionStart === e.value.length,
          typed: e.value.length > 0,
        }
      : null;
  },

  // What a person could see change: markup, form values, address.
  snapshot() {
    const c = document.body.cloneNode(true);
    c.querySelectorAll('[data-live], script, style').forEach((x) => x.remove());
    const f = [...document.querySelectorAll('input, select, textarea')]
      .map((i) => (i.type === 'checkbox' || i.type === 'radio' ? i.checked : i.value))
      .join('|');
    return (
      location.href +
      '\n' +
      f +
      '\n' +
      Math.round(window.scrollX) +
      ',' +
      Math.round(window.scrollY) +
      '\n' +
      c.innerHTML
    );
  },

  scrollToBottom() {
    window.scrollTo(0, document.documentElement.scrollHeight);
    for (const e of document.querySelectorAll('*')) {
      const c = getComputedStyle(e);
      if (/(auto|scroll)/.test(c.overflowY) && e.scrollHeight > e.clientHeight + 1) e.scrollTop = e.scrollHeight;
    }
  },

  scrollToTop() {
    window.scrollTo(0, 0);
    for (const e of document.querySelectorAll('*')) if (e.scrollTop) e.scrollTop = 0;
  },

  popupNear(trigger, phone) {
    const out = [],
      vw = document.documentElement.clientWidth;
    const t = [...document.querySelectorAll('[data-control="' + trigger + '"]')].find((x) => this.visible(x));
    if (!t) return out;
    let p = null;
    const ref = t.getAttribute('aria-controls') || t.getAttribute('data-opens');
    if (ref) p = this.opensTarget(ref).element; // a reference that is not a selector is reported by opens-in-view
    if (!p || !this.visible(p)) p = [...document.querySelectorAll(this.POPUP)].find((x) => this.visible(x));
    if (!p) return out;
    const a = t.getBoundingClientRect(),
      b = p.getBoundingClientRect();
    const gap =
      Math.max(a.left - b.right, b.left - a.right, a.top - b.bottom, b.top - a.bottom, 0) -
      this.estopStripBetween(a, b);
    for (const es of document.querySelectorAll('[data-estop]')) {
      if (!this.visible(es) || es.contains(p) || p.contains(es)) continue;
      const q = es.getBoundingClientRect();
      if (
        Math.min(q.right, b.right) - Math.max(q.left, b.left) > 4 &&
        Math.min(q.bottom, b.bottom) - Math.max(q.top, b.top) > 4
      )
        out.push(['estop', 'open ' + this.name(p) + ' (from ' + trigger + ') and the emergency stop overlap']);
    }
    const sheet = b.width >= vw - 2;
    // a modal dialog filling most of the window is centered on the screen, not placed beside its control
    const modal = p.matches('[aria-modal=true], [role=dialog]') && b.width * b.height >= vw * window.innerHeight * 0.5;
    if (sheet && phone) {
      const bg = this.rgba(getComputedStyle(p).backgroundColor);
      if (bg[3] < 0.99)
        out.push(['popup-near', 'full-width sheet is see-through: ' + this.name(p) + ' opened by ' + trigger]);
    } else if (gap > 24 && !modal) {
      out.push([
        'popup-near',
        this.name(p) + ' opened ' + Math.round(gap) + 'px from its control ' + trigger + ' (limit 24)',
      ]);
    }
    return out;
  },

  // The element a data-opens value names by id or as a CSS selector: {element} or {error}.
  opensTarget(ref) {
    const byId = document.getElementById(ref);
    if (byId) return { element: byId };
    try {
      return { element: document.querySelector(ref) };
    } catch (error) {
      return { error: error.message };
    }
  },

  // [opens-in-view]: the thing a control opens or selects must be on screen.
  opensInView(trigger) {
    const t = [...document.querySelectorAll('[data-control="' + trigger + '"]')].find((x) =>
      x.hasAttribute('data-opens'),
    );
    if (!t) return [];
    const ref = t.getAttribute('data-opens');
    const found = this.opensTarget(ref);
    if (found.error) return [['opens-in-view', trigger + ' has a data-opens that is not an id or a selector: ' + ref]];
    const el = found.element;
    if (!el || !this.visible(el)) return [['opens-in-view', trigger + ' opens ' + ref + ' but it is not showing']];
    const r = el.getBoundingClientRect(),
      vh = window.innerHeight;
    if (r.top < -1 || r.top > vh * 0.9 || r.bottom < 0)
      return [
        [
          'opens-in-view',
          trigger + ' opens ' + ref + ' off screen (top at ' + Math.round(r.top) + 'px, window ' + vh + 'px)',
        ],
      ];
    return [];
  },

  // The cards that have exactly one control. Each result has the ID of the
  // control and a point near a corner of the card.
  cards() {
    const out = [];
    for (const c of document.querySelectorAll('[data-card]')) {
      if (!this.visible(c) || !this.mayPress(c) || c.querySelector('[data-estop], [data-check-skip]')) continue;
      const ids = new Set(
        [...c.querySelectorAll('[data-control]')]
          .filter((x) => this.visible(x))
          .map((x) => x.getAttribute('data-control')),
      );
      if (c.hasAttribute('data-control')) ids.add(c.getAttribute('data-control'));
      if (ids.size !== 1) continue;
      c.scrollIntoView({ block: 'center' });
      const r = c.getBoundingClientRect();
      out.push([Math.min(r.left + 8, window.innerWidth - 1), Math.min(r.top + 8, window.innerHeight - 1), [...ids][0]]);
    }
    return out;
  },

  // After Escape: menus and sheets still showing.
  popupsLeft() {
    return [...document.querySelectorAll(this.POPUP)].filter((x) => this.visible(x)).map((x) => this.name(x));
  },

  // [announce]: finds the controls that announce something to a screen reader.
  announceControls() {
    return [...document.querySelectorAll('[data-announces]')]
      .filter((e) => this.visible(e) && this.mayPress(e))
      .map((e) => e.getAttribute('data-control') || '');
  },

  announceState() {
    const regions = [...document.querySelectorAll('[data-announce]')];
    return {
      regions: regions.length,
      live: regions.every(
        (r) => r.hasAttribute('aria-live') || /^(status|alert|log)$/.test(r.getAttribute('role') || ''),
      ),
      text: regions.map((r) => r.textContent.trim()).join('|'),
    };
  },

  // [double-tap]: ids of controls that submit something (a move, a save, a call).
  submitters() {
    return this.showing('[data-submits]')
      .filter((e) => this.mayPress(e))
      .map((e) => (e.closest('[data-control]') || e).getAttribute('data-control'))
      .filter((id) => id);
  },

  // Returns the announced text and the number of elements on the page. The
  // double-tap check compares these after one click on a submit control and
  // after two clicks.
  outcome() {
    return { announced: this.announceState().text, elements: document.body.getElementsByTagName('*').length };
  },
});
