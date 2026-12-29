// CA-19 (spec 022; contrato/valores.md, «Textos»): ningún texto de `plan/` ni de «Mi plan» lleva un precio, una
// cuenta, un número de Yape ni «paga»; y lo que dice el motivo `en_solo_ver`.
import type { Motivo, VentaMarcada } from '@mi-bodega/cliente';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import ts from 'typescript';

import { conEspacioComun } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import { comoLlega, elPorQue, TRAS_UN_CIERRE, unaMarcada } from '../ventas/tests/marcadas';
import { T } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(EL_23);
});
afterEach(() => jest.useRealTimers());

const PLAN = __dirname;
const MI_PLAN = path.join(__dirname, '../app/mi-plan.tsx');
/** Los que `plan.md` pone en `plan/`, y la pantalla. */
const ARCHIVOS = [
  ...['plan.ts', 'usePlan.ts', 'textos.ts', 'AvisoDelPlan.tsx', 'TarjetaSoloVer.tsx', 'NoSeAnota.tsx'].map(
    (nombre) => path.join(PLAN, nombre),
  ),
  MI_PLAN,
];

/** Todo lo escrito entre comillas o suelto en la pantalla, sin comentarios, nombres ni `import`. */
function escritosEn(archivo: string): string[] {
  const fuente = ts.createSourceFile(
    archivo,
    readFileSync(archivo, 'utf8'),
    ts.ScriptTarget.Latest,
    true,
    archivo.endsWith('x') ? ts.ScriptKind.TSX : ts.ScriptKind.TS,
  );
  const hallados: string[] = [];
  const andar = (nodo: ts.Node) => {
    if (ts.isImportDeclaration(nodo)) return;
    if (
      ts.isStringLiteralLike(nodo) ||
      ts.isJsxText(nodo) ||
      ts.isTemplateHead(nodo) ||
      ts.isTemplateMiddle(nodo) ||
      ts.isTemplateTail(nodo)
    ) {
      hallados.push(nodo.text);
    }
    ts.forEachChild(nodo, andar);
  };
  andar(fuente);
  return hallados;
}
const PROHIBIDO = /S\/|\bsoles?\b|precio|cuesta|costo|yape|plin\b|\bcuentas?\b|\bpag(a|as|ar|o|os|ue|ues)\b|dep[oó]sit|transfer|\d{9}|\d{3} \d{3} \d{3}/i;

describe('CA-19 · sin precios, cuentas ni «paga»', () => {
  it('están los archivos de `plan.md`', () => {
    expect(ARCHIVOS.filter((a) => !existsSync(a)).map((a) => `falta ${path.basename(a)}`)).toEqual([]);
  });

  it('ninguno de sus textos los lleva', () => {
    const deMas = readdirSync(PLAN)
      .filter((nombre) => /\.tsx?$/.test(nombre) && !/\.test\.tsx?$/.test(nombre))
      .map((nombre) => path.join(PLAN, nombre));
    const todos = [...new Set([...ARCHIVOS, ...deMas])].filter((a) => existsSync(a));
    const escritos = todos.flatMap(escritosEn);
    // Que de verdad los leyó.
    expect(escritos.join(' ')).toContain('Mi plan');
    expect(escritos.filter((texto) => PROHIBIDO.test(texto))).toEqual([]);
  });
});

describe('CA-19 · «Ventas por revisar»: `en_solo_ver`', () => {
  const EN_SOLO_VER: Motivo = { motivo: 'en_solo_ver' };
  const decir = (motivos: Motivo[], venta: Partial<VentaMarcada['venta']> = {}) =>
    elPorQue()(comoLlega(unaMarcada(1, venta, motivos))).map(conEspacioComun);

  it('dice que está en las cuentas; anulada, no', () => {
    expect(decir([EN_SOLO_VER])).toEqual([T.marcada]);
    expect(decir([EN_SOLO_VER], { anulada: true })).toEqual([T.marcadaYAnulada]);
  });

  it('CA-7 · con la de un celular cerrado van las dos, y esta al final', () => {
    expect(decir([TRAS_UN_CIERRE, EN_SOLO_VER])).toEqual([
      'Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m. Si no la conoces, anúlala.',
      T.marcada,
    ]);
  });
});
