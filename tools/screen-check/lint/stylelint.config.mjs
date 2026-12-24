// Settings for stylelint (https://stylelint.io/). The script sourcelint.py runs
// stylelint on a page file. A GitHub (https://github.com/) job runs stylelint on
// the style sheets in crates/.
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
    // This check is off. It would refuse the order of the rules in our mockups.
    // The mockups put the rules for the look and the theme after the base
    // rules.
    //
    // TODO: use cascade layers (@layer) to order the rules of the real screens.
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
