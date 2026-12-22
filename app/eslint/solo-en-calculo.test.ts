import path from 'node:path';

import { RuleTester } from 'eslint';
import tseslint from 'typescript-eslint';

const regla = require('./solo-en-calculo');

const raiz = path.resolve(__dirname, '..');
const ruleTester = new RuleTester({
  languageOptions: {
    parser: tseslint.parser,
    parserOptions: { projectService: true, tsconfigRootDir: raiz },
  },
});

// El código de cada caso reemplaza al contenido de un archivo que sí está en el proyecto.
const fuera = path.join(raiz, 'src/diseno.ts');
const dentro = path.join(raiz, 'src/calculo/index.ts');
const dinero = (desde: string) =>
  `import type { Centimos } from '${desde}'; declare const a: Centimos; declare const b: Centimos; `;
const enApp = dinero('./calculo/tipos');

ruleTester.run('solo-en-calculo', regla, {
  valid: [
    { filename: dentro, code: `${dinero('./tipos')}export const s = a + b;` },
    { filename: fuera, code: `${enApp}export const mayor = a > b || a === b;` },
    { filename: fuera, code: 'export const s = 1 + Math.max(2, 3);' },
  ],
  invalid: [
    'export const s = a + b;',
    'let t = a; t += b; export { t };',
    'let t = a; t++; export { t };',
    'export const s = -a;',
    'export const s = Math.max(a, b);',
    'export const s = Math.max(...[a, b]);',
    'declare const c: Centimos | undefined; export const s = (c ?? 0) * 2;',
  ]
    .map((code) => ({ filename: fuera, code: enApp + code, errors: [{ messageId: 'operar' }] }))
    .concat({
      filename: fuera,
      code: `${enApp}export const s = 5 as Centimos;`,
      errors: [{ messageId: 'convertir' }],
    }),
});
