// Checks on the wording and the layout of a screen: words, repeated actions, what comes first,
// raw links, text outside its box, parts over text, and fields without hints.
// This file is one JavaScript object literal. screencheck/session.py joins all the files in
// this folder into one object, so methods call each other with `this`.
({
  // [words]: text using a word that must not be used. rules: {phrases: [{phrase, use}], regexes: [{regex, use}]}.
  wordProblems(rules) {
    const out = [];
    for (const e of this.textElements()) {
      if (e.closest('[data-copy-ok]')) continue;
      const t = this.ownText(e);
      for (const { phrase, use } of rules.phrases)
        if (new RegExp('\\b' + phrase.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '\\b', 'i').test(t))
          out.push(['words', '"' + phrase + '" is not used; say "' + use + '": ' + this.label(e)]);
      for (const { regex, use } of rules.regexes)
        if (new RegExp(regex, 'i').test(t))
          out.push(['words', 'wording to avoid (' + regex + '); say ' + use + ': ' + this.label(e)]);
    }
    return out;
  },

  // [help-text]: each control's help entry (data-help), as [label, text]; screencheck/help_text.py judges them.
  helpTexts() {
    return [...document.querySelectorAll('[data-help]')].map((e) => [this.label(e), e.getAttribute('data-help')]);
  },

  // What a control does, as a key: where it goes, or the action it carries.
  targetOf(e) {
    const href = e.getAttribute('href');
    if (href)
      return (
        'go:' + (href.startsWith('#') || !URL.canParse(href, location.href) ? href : new URL(href, location.href).href)
      );
    const act = e.getAttribute('data-action') || e.getAttribute('data-act');
    return act ? 'do:' + act + ':' + (e.getAttribute('data-v') || e.getAttribute('data-id') || '') : null;
  },

  // [duplicate-action]: two controls in one view that have the same name or the
  // same target. If a control is in a list item, a table row, or a card, the
  // check ignores the name of that control. The check looks at the content of
  // the view. The content does not include the job navigation, which every view
  // shows. A control in the content can go to the same place as an entry in the
  // job navigation. The check does not count those two as duplicates. If two
  // navigation groups of the same level both link to one place, [nav-once]
  // reports that.
  duplicateActionProblems() {
    const byName = new Map(),
      byTarget = new Map(),
      out = [];
    const rowish = 'li, tr, [data-card], [role=listitem], [role=row]';
    const navs = this.jobNavigation();
    for (const e of this.showing(this.CONTROL_SELECTOR)) {
      if (e.closest('svg, [aria-hidden="true"], [data-nav-ok]') || e.closest('[data-dup-ok]:not([data-dup-ok=""])'))
        continue;
      if (navs.some((n) => n.contains(e))) continue;
      const name = (e.getAttribute('aria-label') || this.text(e, 60)).toLowerCase();
      if (name && !e.closest(rowish)) byName.set(name, [...(byName.get(name) || []), e]);
      const target = this.targetOf(e);
      if (target) byTarget.set(target, [...(byTarget.get(target) || []), e]);
    }
    for (const [name, list] of byName)
      if (list.length > 1)
        out.push([
          'duplicate-action',
          list.length + ' controls named "' + name + '" in one view: ' + this.label(list[0]),
        ]);
    // the layout name and the Home control both go home on purpose: Home is always one tap away
    for (const [target, list] of byTarget)
      if (list.length > 1 && !list.every((x) => x.closest(rowish)) && !list.some((x) => x.closest('[data-home]')))
        out.push([
          'duplicate-action',
          list.length + ' controls with the same target ' + target + ': ' + this.label(list[0]),
        ]);
    return out;
  },

  // Finds the elements marked data-nav-level="job". Pages put this mark on the
  // bottom bar or the side column. A control there can open more of the
  // navigation, such as the More sheet. An aria-controls or data-opens
  // attribute names the sheet, and the sheet is part of the result.
  jobNavigation() {
    const navs = [...document.querySelectorAll('[data-nav-level="job"]')];
    for (const control of navs.flatMap((n) => [...n.querySelectorAll('[aria-controls], [data-opens]')])) {
      const ref = control.getAttribute('aria-controls') || control.getAttribute('data-opens');
      const sheet = this.opensTarget(ref).element; // a reference that is not a selector is reported by opens-in-view
      if (sheet) navs.push(sheet);
    }
    return navs;
  },

  // [content-first]: on a phone, the main content starts in the top third of
  // the window. The tabs of the view stay on one row. The page marks them
  // data-nav-level="view".
  contentFirstProblems(phone) {
    if (!phone || window.innerWidth > this.PHONE_WIDTH) return [];
    const out = [],
      tabs = this.showing('[data-nav-level="view"]')[0];
    if (tabs) {
      const shown = [...tabs.children].filter((c) => this.visible(c));
      const tops = shown.map((c) => [this.text(c, 16), Math.round(c.getBoundingClientRect().top)]);
      const rows = this.rowCount(
        tops.map(([, top]) => top),
        Math.min(...shown.map((c) => c.getBoundingClientRect().height)) / 2,
      );
      if (rows > 1)
        out.push([
          'content-first',
          'the view tabs wrap onto ' +
            rows +
            ' rows: ' +
            this.name(tabs) +
            ' (tab tops: ' +
            tops.map(([text, top]) => text + '@' + top).join(', ') +
            '; strip ' +
            Math.round(tabs.getBoundingClientRect().width) +
            'px wide)',
        ]);
    }
    const content =
      this.showing('[data-region="content"]')[0] ||
      this.showing('main h1, main h2, main ul, main ol, main form, main table').find((x) => !tabs || !tabs.contains(x));
    if (content && content.getBoundingClientRect().top > window.innerHeight / 3)
      out.push([
        'content-first',
        'the content starts ' +
          Math.round(content.getBoundingClientRect().top) +
          'px down, below the top third: ' +
          this.name(content),
      ]);
    return out;
  },

  // How many rows a set of tops makes: a top more than `tolerance` below the row above starts a new row, so
  // a pressed tab drawn a few pixels lower is still on its row.
  rowCount(tops, tolerance) {
    let rows = 0,
      rowTop = -Infinity;
    for (const top of [...tops].sort((a, b) => a - b)) {
      if (top - rowTop <= tolerance) continue;
      rows++;
      rowTop = top;
    }
    return rows;
  },

  // [raw-link]: finds a link that has no style from the page. The browser
  // underlines such a link and colors it blue or purple.
  rawLinkProblems() {
    const plain = ['rgb(0, 0, 238)', 'rgb(85, 26, 139)', 'rgb(158, 158, 255)', 'rgb(208, 173, 240)'];
    return this.showing('a[href]')
      .filter(
        (a) =>
          !a.closest('svg') &&
          /underline/.test(getComputedStyle(a).textDecorationLine) &&
          plain.includes(getComputedStyle(a).color),
      )
      .map((a) => ['raw-link', 'a link with no style from the page: ' + this.label(a)]);
  },

  // [autofocus]: a control that takes focus as the page loads, which moves a screen reader past what comes
  // first. A dialog or popover is the exception: its control takes focus only when it opens.
  autofocusProblems() {
    return this.showing('[autofocus]')
      .filter((e) => !e.closest('dialog, [popover]'))
      .map((e) => ['autofocus', 'takes keyboard focus as the page loads: ' + this.label(e)]);
  },

  // [tooltip-only]: a title attribute with words the element does not show.
  tooltipOnlyProblems() {
    const out = [];
    for (const e of this.showing('[title]:not(iframe)')) {
      const title = e.getAttribute('title').trim().replace(/\s+/g, ' ');
      if (!this.text(e, Infinity).includes(title) && e.value !== title)
        out.push(['tooltip-only', 'only a tooltip has the words "' + title + '": ' + this.label(e)]);
    }
    return out;
  },

  // [new-tab]: a link that opens a new tab has a visible warning inside it. The warning is either words or a
  // picture with a name for screen readers.
  newTabProblems() {
    const warns = (e) => this.shown(e) && (this.text(e) || e.getAttribute('aria-label') || e.getAttribute('alt'));
    return this.showing('a[target="_blank"]')
      .filter((a) => ![...a.querySelectorAll('[data-new-tab]')].some(warns))
      .map((a) => ['new-tab', 'opens a new tab without a warning: ' + this.label(a)]);
  },

  // Finds the nearest box around a text. The box is a control, a card, or any
  // element with a background or a border.
  nearestBox(e) {
    for (let x = e; x && x !== document.body; x = x.parentElement) {
      const c = getComputedStyle(x);
      const painted =
        this.rgba(c.backgroundColor)[3] > 0.05 || c.backgroundImage !== 'none' || parseFloat(c.borderTopWidth) >= 1;
      if (x.matches('[data-component], [data-card], button, [role=button], label') || painted) return x;
    }
    return null;
  },

  // A scroll area can hide part of a line of text. The function returns the part that a person sees before scrolling. It
  // checks `box` and every scroll area between the text and `box`.
  shownInScrollAreas(line, e, box) {
    const part = { left: line.left, top: line.top, right: line.right, bottom: line.bottom };
    for (let x = e; x && x !== box.parentElement; x = x.parentElement) {
      if (!/auto|scroll/.test(getComputedStyle(x).overflow)) continue;
      const area = x.getBoundingClientRect();
      part.left = Math.max(part.left, area.left);
      part.top = Math.max(part.top, area.top);
      part.right = Math.min(part.right, area.right);
      part.bottom = Math.min(part.bottom, area.bottom);
    }
    return part;
  },

  // [text-outside-box]: a text's lines must lie inside the border box of the control, card, or tile it is in.
  textOutsideBoxProblems() {
    const out = [],
      range = document.createRange();
    for (const e of this.textElements()) {
      const box = this.nearestBox(e);
      if (!box || e.closest('svg')) continue;
      const b = box.getBoundingClientRect();
      for (const n of [...e.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
        range.selectNodeContents(n);
        const r = [...range.getClientRects()]
          .map((line) => this.shownInScrollAreas(line, e, box))
          .filter((q) => q.right > q.left && q.bottom > q.top)
          .find((q) => q.left < b.left - 1 || q.right > b.right + 1 || q.top < b.top - 1 || q.bottom > b.bottom + 1);
        if (r) {
          out.push(['text-outside-box', 'text sticks out of its ' + this.name(box) + ': ' + this.label(e)]);
          break;
        }
      }
    }
    return out;
  },

  // Picture frames: an image, drawing, role=img, a box with a background image, or a data-placeholder box.
  pictureFrames() {
    return this.showing('body *').filter((f) => {
      if (f.hasAttribute('data-decoration') || f.closest('svg') || f.tagName === 'BODY') return false;
      const r = f.getBoundingClientRect();
      if (r.width < 24 || r.height < 24 || r.width > document.documentElement.clientWidth * 0.95) return false;
      if (f.matches('img, picture, svg, [role=img], [data-placeholder]')) return true;
      // Count a box with a background image as a picture if it has few words
      // and no controls. Panels and boards can have a texture as their
      // background image. Pages mark them with data-surface, and this check
      // skips them.
      return (
        /url\(/.test(getComputedStyle(f).backgroundImage) &&
        !f.closest('[data-surface]') &&
        !f.querySelector(this.CONTROL_SELECTOR) &&
        this.text(f, 200).length <= this.PICTURE_TEXT_MAX
      );
    });
  },

  // [text-outside-box]: a label laid over a picture (a PLACEHOLDER band, a caption badge) must stay inside the
  // picture's frame: its box, or the text, may not run past the picture's edge once it overlaps the picture.
  textOverPictureProblems() {
    const out = [],
      frames = this.pictureFrames();
    for (const e of this.textElements()) {
      const box = this.nearestBox(e) || e;
      const b = box.getBoundingClientRect();
      for (const f of frames) {
        if (box.contains(f) || this.barOf(box) || this.barOf(f)) continue; // pinned bars float over content on purpose
        const r = f.getBoundingClientRect();
        const w = Math.min(b.right, r.right) - Math.max(b.left, r.left),
          h = Math.min(b.bottom, r.bottom) - Math.max(b.top, r.top);
        if (w <= 0 || h <= 0) continue;
        const inside = (w * h) / (b.width * b.height);
        const spills = b.left < r.left - 1 || b.right > r.right + 1 || b.top < r.top - 1 || b.bottom > r.bottom + 1;
        if (inside >= 0.2 && spills) {
          out.push([
            'text-outside-box',
            'text laid over a picture runs past its edge: ' + this.label(e) + ' over ' + this.name(f),
          ]);
          break;
        }
      }
    }
    return out;
  },

  // [part-over-text]: some controls contain a painted part, such as a toggle, a
  // bar, or a picture. If that part lies over text in the same control, the
  // check reports the part. If the part contains the text, the check does not
  // report it.
  partOverTextProblems() {
    const out = [];
    for (const control of this.showing('[data-component], [data-card], button, [role=button], label')) {
      const texts = this.textElements().filter((t) => control.contains(t));
      for (const p of control.querySelectorAll('*')) {
        if (
          !this.visible(p) ||
          p.closest('svg') ||
          this.ownText(p) ||
          (p.querySelector('*') && [...p.querySelectorAll('*')].some((x) => this.ownText(x)))
        )
          continue;
        const c = getComputedStyle(p);
        const painted =
          this.rgba(c.backgroundColor)[3] > 0.05 ||
          c.backgroundImage !== 'none' ||
          parseFloat(c.borderTopWidth) >= 1 ||
          c.boxShadow !== 'none';
        if (!painted || c.position === 'static') continue;
        const over = texts.find((t) => !p.contains(t) && this.overlaps(p.getBoundingClientRect(), t));
        if (over) out.push(['part-over-text', this.name(p) + ' lies over the text ' + this.label(over)]);
      }
    }
    return out;
  },

  // [field-hint]: an empty text field needs a placeholder or a visible label, so that people know what to type. In a
  // search field, the placeholder ends in an ellipsis. A placeholder must fit inside its field.
  fieldHintProblems() {
    const out = [],
      fields =
        'input:not([type]), input[type=text], input[type=search], input[type=email], input[type=tel], input[type=url], input[type=number], textarea, [contenteditable=""], [contenteditable=true]';
    for (const f of this.showing(fields)) {
      const placeholder = (f.getAttribute('placeholder') || '').trim();
      const labeled =
        [...(f.labels || [])].some((l) => this.visible(l) && l.textContent.trim()) ||
        (f.getAttribute('aria-labelledby') || '').split(/\s+/).some((id) => {
          const x = document.getElementById(id);
          return x && this.visible(x) && x.textContent.trim();
        });
      const empty = !(f.value || f.textContent || '').trim();
      if (empty && !placeholder && !labeled)
        out.push(['field-hint', 'an empty field with no placeholder or visible label: ' + this.name(f)]);
      const search = f.type === 'search' || f.matches('[role=search] input') || /search|find/i.test(f.id + f.name);
      const listed = this.listedHints(f);
      if (!listed)
        out.push([
          'field-hint',
          'data-hints is not a JSON list of strings, so its hints are not checked: ' + this.name(f),
        ]);
      for (const variant of this.hintVariants(f, listed || [])) {
        if (!this.placeholderFits(f, variant))
          out.push(['field-hint', 'the hint "' + variant + '" is wider than its field: ' + this.name(f)]);
        // Direction marks (as right-to-left text carries) are invisible; the ellipsis is the last thing seen.
        if (search && !/(…|\.\.\.)[\u200e\u200f\u202a-\u202e\u2066-\u2069]*$/.test(variant))
          out.push(['field-hint', 'a search field\'s hint should end in "…": ' + this.name(f) + ' "' + variant + '"']);
      }
    }
    return out;
  },

  // The hints a field lists in data-hints, as a JSON array of rotating examples, other looks, other states,
  // and later every language. Returns null when the attribute holds no such list.
  listedHints(f) {
    try {
      const listed = JSON.parse(f.getAttribute('data-hints') || '[]');
      return Array.isArray(listed) ? listed : null;
    } catch {
      return null;
    }
  },

  // Returns every hint that a field can show. The hint showing now comes first,
  // and the hints in `listed` follow.
  hintVariants(f, listed) {
    return [...new Set([f.getAttribute('placeholder') || '', ...listed].map((x) => String(x).trim()).filter(Boolean))];
  },

  // True if a placeholder fits inside its field. The width is measured in the
  // font and letter spacing of the field.
  placeholderFits(f, text) {
    const c = getComputedStyle(f);
    if (!this._hint) this._hint = document.createElement('canvas').getContext('2d');
    this._hint.font = c.font;
    this._hint.letterSpacing = c.letterSpacing === 'normal' ? '0px' : c.letterSpacing;
    const room = f.clientWidth - parseFloat(c.paddingLeft) - parseFloat(c.paddingRight);
    return this._hint.measureText(text).width <= room + 0.5;
  },

  // Pseudo-localizes text and placeholders with the pseudo-localization library's `strategy`. 'accented'
  // also grows each text to its translated length (TRANSLATION_GROWTH); 'bidi' writes it right to left, with
  // the page mirrored. For the long-language pass; the library is loaded first (long_language.py).
  pseudoLocalize(strategy) {
    const localize = (text) => {
      const done = window.__scPseudo(text, { strategy });
      return strategy === 'accented' ? this.grownToTranslatedLength(done, text.trim().length) : done;
    };
    for (const n of this.pseudoTextNodes()) n.textContent = localize(n.textContent);
    for (const e of this.pseudoFields()) e.setAttribute('placeholder', localize(e.getAttribute('placeholder')));
    if (strategy === 'bidi') document.documentElement.dir = 'rtl';
  },

  // Lengthens a pseudo-localized text. `length` is the length of the original
  // text. The new length is `length` times a factor. The function takes that
  // factor from the TRANSLATION_GROWTH entry for `length`. The added letters go
  // into the last word, after its last letter. Trailing punctuation, such as a
  // hint's ellipsis, then stays at the end.
  grownToTranslatedLength(text, length) {
    const factor = this.TRANSLATION_GROWTH.find(([most]) => length <= most)[1];
    const letters = text.replace(/[^\p{L}]/gu, '') || 'ȧ';
    const cut = text.search(/\p{L}[^\p{L}]*$/u) + 1 || text.length;
    let pad = '';
    while (text.trim().length + pad.length < Math.round(length * factor)) pad += letters[pad.length % letters.length];
    return text.slice(0, cut) + pad + text.slice(cut);
  },

  // Replaces visible text and placeholders with two or three Chinese
  // characters. The long-language pass uses this to try short text.
  pseudoShortText() {
    const short = (text) => (text.trim().length > 12 ? '確認済' : '確認');
    for (const n of this.pseudoTextNodes()) n.textContent = short(n.textContent);
    for (const e of this.pseudoFields()) e.setAttribute('placeholder', short(e.getAttribute('placeholder')));
  },

  // Makes the text as tall as Thai and many other scripts can be. Each word is followed by a Thai word
  // with tone marks, with combining marks piled on the Thai word's last letter.
  pseudoTallText() {
    const tall = (text) => text.replace(/[A-Za-zÀ-ÿ0-9]+/g, (w) => w + 'ปู่ที่\u0301\u0302\u0303\u0323\u0324');
    for (const n of this.pseudoTextNodes()) n.textContent = tall(n.textContent);
    for (const e of this.pseudoFields()) e.setAttribute('placeholder', tall(e.getAttribute('placeholder')));
  },

  // Returns the elements whose placeholders a translator would change. The browser sets an element's `translate`
  // property to false if the element, or a box around it, is marked translate="no".
  pseudoFields() {
    return [...document.querySelectorAll('[placeholder]')].filter((e) => e.translate !== false);
  },

  // Returns each text node that a translator would change. Text in scripts, styles, and drawings is left out.
  pseudoTextNodes() {
    const found = [],
      walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode())
      if (
        n.textContent.trim() &&
        n.parentElement &&
        !n.parentElement.closest('script, style, svg') &&
        n.parentElement.translate !== false
      )
        found.push(n);
    return found;
  },

  // [ink-clipped]: letters whose top or bottom is cut off. Some letters, such
  // as those with stacked marks, are taller than their line box. The element
  // that holds the text, or an element around it, can hide everything outside
  // its own box. If the letters reach past that box, the check reports the
  // text.
  inkClippedProblems() {
    const out = [],
      range = document.createRange();
    if (!this._ink) this._ink = document.createElement('canvas').getContext('2d');
    for (const e of this.textElements()) {
      const clip = this.clipperOf(e);
      if (!clip) continue;
      const style = getComputedStyle(e),
        box = clip.getBoundingClientRect();
      this._ink.font = style.font;
      for (const n of [...e.childNodes].filter((x) => x.nodeType === 3 && x.textContent.trim())) {
        range.selectNodeContents(n);
        const r = range.getClientRects()[0];
        if (!r) continue;
        const m = this._ink.measureText(n.textContent.trim());
        const baseline = r.top + m.fontBoundingBoxAscent,
          top = baseline - m.actualBoundingBoxAscent,
          bottom = baseline + m.actualBoundingBoxDescent;
        if (top < box.top - 0.5 || bottom > box.bottom + 0.5) {
          out.push([
            'ink-clipped',
            'the letters stand ' +
              Math.round(Math.max(box.top - top, bottom - box.bottom)) +
              'px beyond the box that clips them: ' +
              this.label(e),
          ]);
          break;
        }
      }
    }
    return out;
  },

  // The nearest box that clips this element's text vertically: the element
  // itself or an ancestor with overflow hidden or clip. If a box scrolls, a
  // person can still reach the text that it hides. The function skips that box.
  clipperOf(e) {
    for (let x = e; x && x !== document.body; x = x.parentElement)
      if (/^(hidden|clip)$/.test(getComputedStyle(x).overflowY)) return x;
    return null;
  },

  // True if CJK text would draw as empty boxes. The function checks if a CJK
  // character looks the same as a character that no font has.
  cjkShowsAsBoxes() {
    const g = document.createElement('canvas').getContext('2d');
    g.font = getComputedStyle(document.body).font;
    const draw = (ch) => {
      g.clearRect(0, 0, 60, 40);
      g.fillText(ch, 4, 28);
      return g.getImageData(0, 0, 60, 40).data.join(',');
    };
    return draw('確') === draw(String.fromCodePoint(0x10ffff));
  },
});
