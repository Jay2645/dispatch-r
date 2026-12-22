// The stylelint settings for the screen check's source lint (screencheck/sourcelint.py).
export default {
  extends: ['stylelint-config-recommended'],
  plugins: [
    'stylelint-declaration-strict-value',
    'stylelint-plugin-logical-css',
    'stylelint-high-performance-animation',
    '@double-great/stylelint-a11y',
  ],
  overrides: [{ files: ['**/*.html'], customSyntax: 'postcss-html' }],
  rules: {
    // Off on purpose: the mockups layer the look and theme overrides after the base rules, so a later, more
    // general rule overriding an earlier specific one is intended. The real screens will order this with CSS
    // cascade layers (@layer) instead.
    'no-descending-specificity': null,
    'scale-unlimited/declaration-strict-value': [
      ['/color$/', 'fill', 'stroke', 'font-family', 'z-index'],
      {
        ignoreValues: ['transparent', 'inherit', 'currentColor', 'none', 'auto', '0', '1'],
        ignoreFunctions: true,
        disableFix: true,
      },
    ],
    'logical-css/require-logical-properties': true,
    'logical-css/require-logical-keywords': true,
    'plugin/no-low-performance-animation-properties': true,
    'a11y/no-outline-none': true,
    'a11y/no-text-align-justify': true,
    'a11y/media-prefers-reduced-motion': true,
  },
};
