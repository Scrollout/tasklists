import js from '@eslint/js';
import svelte from 'eslint-plugin-svelte';
import globals from 'globals';
import ts from 'typescript-eslint';

const ALLOWED_NUMBERS = [0, 1, -1];

export default ts.config(
  {
    ignores: [
      'build/',
      '.svelte-kit/',
      'node_modules/',
      'src/lib/generated/',
      'src/lib/paraglide/',
      'playwright-report/',
      'test-results/',
    ],
  },
  js.configs.recommended,
  ...ts.configs.recommended,
  ...svelte.configs.recommended,
  {
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
  },
  {
    files: ['**/*.ts', '**/*.svelte'],
    languageOptions: {
      parserOptions: { projectService: false, extraFileExtensions: ['.svelte'] },
    },
    rules: {
      '@typescript-eslint/no-magic-numbers': [
        'error',
        { ignore: ALLOWED_NUMBERS, ignoreArrayIndexes: false, ignoreDefaultValues: false },
      ],
    },
  },
  {
    files: ['**/*.svelte', '**/*.svelte.ts'],
    languageOptions: { parserOptions: { parser: ts.parser } },
  },
  {
    // Scripts format tables of letters and sizes; keep the magic-number rule on them too.
    files: ['scripts/*.ts'],
    rules: {},
  },
);
