// The stylelint (https://stylelint.io/) settings for the [too-new]
// check on a page's CSS.
export default {
  plugins: ['stylelint-plugin-use-baseline'],
  overrides: [{ files: ['**/*.html'], customSyntax: 'postcss-html' }],
  rules: { 'plugin/use-baseline': [true, { available: 'widely' }] },
};
