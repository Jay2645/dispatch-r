// The ESLint (https://eslint.org/) settings for the [too-new] check on
// a page's elements and attributes.
import html from '@html-eslint/eslint-plugin';

export default [
  {
    files: ['**/*.html'],
    plugins: { '@html-eslint': html },
    language: '@html-eslint/html',
    rules: { '@html-eslint/use-baseline': ['error', { available: 'widely' }] },
  },
];
