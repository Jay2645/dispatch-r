// Changing the fonts and text size of a page, for the phone-font check. This file is one JavaScript object literal.
({
  // Marks every element drawn in a system font or a generic sans serif font.
  // The phone-font check then changes the font of the marked elements. This
  // function also waits for the font called `name` to load.
  markGenericFonts(name) {
    const generic =
      /^(system-ui|-apple-system|blinkmacsystemfont|ui-sans-serif|sans-serif|segoe ui|roboto|helvetica neue|arial)$/i;
    for (const e of document.querySelectorAll('body *')) {
      const first = getComputedStyle(e)
        .fontFamily.split(',')[0]
        .trim()
        .replace(/^["']|["']$/g, '');
      if (generic.test(first)) e.setAttribute('data-sc-font', '');
    }
    return document.fonts
      .load('16px "' + name + '"')
      .then(() => document.fonts.ready)
      .then(() => undefined);
  },

  // Makes all text bigger by a factor. The sizes are read before any of them
  // changes, because the size of one element can depend on the element around
  // it. Text in drawings stays as it is, because a phone's text size setting
  // does not change it.
  scaleText(factor) {
    const sizes = [...document.querySelectorAll('body *')]
      .filter((e) => !e.closest('svg'))
      .map((e) => [e, parseFloat(getComputedStyle(e).fontSize)]);
    for (const [e, size] of sizes) e.style.setProperty('font-size', size * factor + 'px', 'important');
  },
});
