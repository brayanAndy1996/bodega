// `compartirPdf` (spec 018, plan.md, «Firmas»; CA-16 y CA-22): sus tres respuestas, sin lanzar.
import { compartirPdf } from './compartir';
import { ARCHIVO, disco, menu, prepararModulos } from './tests/modulos';

const mockRoto = { archivos: false };
jest.mock('expo-file-system', () => {
  const { archivos } = jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos');
  return {
    __esModule: true,
    Paths: archivos.Paths,
    get File() {
      if (mockRoto.archivos) throw new Error("Cannot find native module 'FileSystem'");
      return archivos.File;
    },
  };
});
jest.mock('expo-sharing', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').compartir,
);

const pdf = (texto: string) => new Uint8Array(Buffer.from(texto, 'utf8'));
beforeEach(() => {
  prepararModulos();
  mockRoto.archivos = false;
});

it('cerrado: uno solo, «Etiquetas.pdf», y el segundo reemplaza al primero', async () => {
  await expect(compartirPdf(pdf('%PDF uno'))).resolves.toBe('cerrado');
  await expect(compartirPdf(pdf('%PDF dos'))).resolves.toBe('cerrado');
  expect([...disco.archivos]).toEqual([[ARCHIVO, '%PDF dos']]);
  expect(menu.abiertos.map((a) => a.direccion)).toEqual([ARCHIVO, ARCHIVO]);
});

it('sin_espacio: no abre el menú', async () => {
  disco.falla = 'escribir';
  await expect(compartirPdf(pdf('%PDF'))).resolves.toBe('sin_espacio');
  expect(menu.abiertos).toEqual([]);
});

it('sin_modulo: no se puede compartir, el menú falla o falta el de archivos', async () => {
  menu.disponible = false;
  await expect(compartirPdf(pdf('%PDF'))).resolves.toBe('sin_modulo');
  expect(disco.archivos.size).toBe(0);
  menu.disponible = true;
  menu.falla = true;
  await expect(compartirPdf(pdf('%PDF'))).resolves.toBe('sin_modulo');
  menu.falla = false;
  mockRoto.archivos = true;
  await expect(compartirPdf(pdf('%PDF'))).resolves.not.toBe('cerrado');
  expect(menu.abiertos).toEqual([]);
});
