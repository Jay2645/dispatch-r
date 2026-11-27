// The ESLint settings for the screen check's page-side checks. Run from the repository root (patterns are
// read from there when the settings are named with --config), after `npm ci --prefix tools/screen-check/lint`:
//
//   npx --prefix tools/screen-check/lint eslint --config tools/screen-check/lint/eslint.config.mjs tools/screen-check/js
import js from '@eslint/js';
import comments from '@eslint-community/eslint-plugin-eslint-comments/configs';
import globals from 'globals';

const files = ['tools/screen-check/js/**/*.js'];

export default [
  // Each file is one object literal that check.py runs in the page, so the browser's globals are known.
  { files, ...js.configs.recommended, languageOptions: { sourceType: 'script', globals: globals.browser } },
  { files, ...comments.recommended },
  {
    files,
    rules: {
      // The page-side checks return what they find; a console call there is a leftover.
      'no-console': 'error',
      // A switched-off rule says why, after " -- ".
      '@eslint-community/eslint-comments/require-description': 'error',
    },
  },
];
