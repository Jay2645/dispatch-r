// The ESLint settings for the screen check's page-side checks. Run from the repository root (patterns are
// read from there when the settings are named with --config), after `npm ci --prefix tools/screen-check/lint`:
//
//   npx --prefix tools/screen-check/lint eslint --config tools/screen-check/lint/eslint.config.mjs --suppressions-location tools/screen-check/lint/eslint-suppressions.json tools/screen-check/js
//
// eslint-suppressions.json counts the older functions that are over a limit. After splitting one, run the
// same command with --prune-suppressions. Never add to the list.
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
      // The bad case leaves early, so nothing follows a return in an else.
      'no-else-return': ['error', { allowElseIf: false }],
      // The same limits as ruff.toml and clippy.toml set.
      'max-lines-per-function': ['error', { max: 60, skipBlankLines: true, skipComments: true }],
      complexity: ['error', 10],
      'max-depth': ['error', 3],
      // A switched-off rule has a reason after " -- ".
      '@eslint-community/eslint-comments/require-description': 'error',
    },
  },
];
