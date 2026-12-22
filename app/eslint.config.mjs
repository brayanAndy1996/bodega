import js from '@eslint/js';
import { defineConfig, globalIgnores } from 'eslint/config';
import tseslint from 'typescript-eslint';

import soloEnCalculo from './eslint/solo-en-calculo.js';

export default defineConfig(
  globalIgnores(['.expo/', 'dist/', 'expo-env.d.ts']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [js.configs.recommended, tseslint.configs.recommendedTypeChecked],
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
    plugins: { dinero: { rules: { 'solo-en-calculo': soloEnCalculo } } },
    rules: {
      'dinero/solo-en-calculo': 'error',
    },
  },
  {
    // La prueba de la regla carga el .js con require().
    files: ['eslint/**/*.test.ts'],
    rules: {
      '@typescript-eslint/no-require-imports': 'off',
      '@typescript-eslint/no-unsafe-assignment': 'off',
      '@typescript-eslint/no-unsafe-argument': 'off',
    },
  },
);
