// El código escrito o escaneado (spec 004, CA-3; valores.md, «Código»). Los casos son los de
// `vectores/codigos.json`, los mismos que pasa Rust.
import vectores from '../../../vectores/codigos.json';
import { leerCodigo } from './codigo';

it('el archivo de vectores tiene casos', () => {
  expect(vectores.leer.length).toBeGreaterThan(20);
  expect(vectores.propio.filter((c) => c.codigo).length).toBeGreaterThan(5);
});

it.each(vectores.leer)('CA-3 · «$texto» da $codigo', ({ texto, codigo }) => {
  expect(leerCodigo(texto)).toBe(codigo);
});

// El código propio lo asigna el servidor; la app solo tiene que aceptarlo.
it.each(vectores.propio.filter((c) => c.codigo !== null))(
  'CA-3 · el código propio $codigo se acepta',
  ({ codigo }) => {
    expect(leerCodigo(codigo)).toBe(codigo);
  },
);
