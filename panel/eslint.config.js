import js from '@eslint/js';
import { defineConfig, globalIgnores } from 'eslint/config';
import tseslint from 'typescript-eslint';

const SIN_GUARDAR = 'El panel no guarda nada en el navegador: la sesión vive solo en la memoria.';
const SIN_HTML = 'Lo que se muestra es siempre texto: un nombre podría traer código.';

const almacenes = ['localStorage', 'sessionStorage', 'indexedDB', 'cookieStore'];
const conHtml = ['innerHTML', 'outerHTML', 'insertAdjacentHTML', 'srcdoc'];

export default defineConfig(
  globalIgnores(['dist/']),
  {
    files: ['**/*.{ts,tsx}'],
    extends: [js.configs.recommended, tseslint.configs.recommendedTypeChecked],
    languageOptions: {
      parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname },
    },
  },
  {
    files: ['**/*.{ts,tsx}'],
    // Las pruebas miran el almacenamiento para comprobar que el panel no lo usa.
    ignores: ['src/tests/**'],
    rules: {
      'no-console': 'error',
      'no-restricted-globals': [
        'error',
        ...almacenes.map((name) => ({ name, message: SIN_GUARDAR })),
      ],
      // Sin decir de qué objeto: también vale para `window.document.cookie` o `const { cookie } = document`.
      'no-restricted-properties': [
        'error',
        ...[...almacenes, 'cookie'].map((property) => ({ property, message: SIN_GUARDAR })),
        ...conHtml.map((property) => ({ property, message: SIN_HTML })),
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector:
            ':matches(JSXAttribute[name.name=/^(dangerouslySetInnerHTML|srcDoc)$/], Property[key.name="dangerouslySetInnerHTML"], Property[key.value="dangerouslySetInnerHTML"])',
          message: SIN_HTML,
        },
      ],
    },
  },
);
