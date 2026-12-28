// `ponerFoto`, `quitarFoto` y `bajarFoto` (spec 019, plan.md, «Contratos»): lo que envían, byte por
// byte, y lo que entregan. Son la base de CA-17 y CA-20.
import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { GLORIA } from '../productos/tests/datos';
import { elCliente, idDeFoto, laDelServidor } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const X = idDeFoto(1);
const Y = idDeFoto(2);
/** Todos los valores de un byte: si algo lo trata como texto, cambian. */
const CRUDA = laDelServidor(1, 153_600);
for (let i = 0; i < 256; i += 1) CRUDA[1000 + i] = i;

const poner = (antes: string | null = null) =>
  elCliente().ponerFoto(URL_BASE, TOKEN, GLORIA.id, Y, antes, CRUDA);
const quitar = () => elCliente().quitarFoto(URL_BASE, TOKEN, GLORIA.id, X);
const bajar = () => elCliente().bajarFoto(URL_BASE, TOKEN, X);
const LAS_TRES = {
  poner_foto: () => poner(),
  quitar_foto: () => quitar(),
  ver_foto: () => bajar(),
};
type Cual = keyof typeof LAS_TRES;
const CUALES = Object.keys(LAS_TRES) as Cual[];

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  servidor.productos = [GLORIA];
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const autorizacion = `Bearer ${TOKEN}`;

it('CA-17 · poner envía el JPEG sin cambiarle un byte, y sin `antes` si no tenía', async () => {
  const resultado = await poner();
  expect(resultado).toMatchObject({ estado: 'listo', datos: { id: GLORIA.id, foto: Y } });
  expect(servidor.pedidos).toHaveLength(1);
  expect(servidor.pedidos[0]).toMatchObject({
    metodo: 'PUT',
    url: `${URL_BASE}/v1/productos/${GLORIA.id}/foto/${Y}`,
    autorizacion,
  });
  expect(Buffer.from(servidor.pedidos[0]!.bytes!).equals(Buffer.from(CRUDA))).toBe(true);
});

it('CA-17 · poner sobre otra dice cuál se veía', async () => {
  servidor.productos = [{ ...GLORIA, foto: X }];
  await expect(poner(X)).resolves.toMatchObject({ estado: 'listo', datos: { foto: Y } });
  expect(servidor.fotosPuestas()).toEqual([[Y, X]]);
});

it('CA-15 · quitar', async () => {
  servidor.productos = [{ ...GLORIA, foto: X }];
  const resultado = await quitar();
  expect(resultado).toMatchObject({ estado: 'listo', datos: { id: GLORIA.id } });
  expect(resultado).not.toHaveProperty('datos.foto');
  expect(servidor.pedidos.map((p) => [p.metodo, p.ruta, p.autorizacion])).toEqual([
    ['DELETE', `/v1/productos/${GLORIA.id}/foto/${X}`, autorizacion],
  ]);
});

it('CA-20 · bajar entrega los mismos bytes', async () => {
  servidor.productos = [{ ...GLORIA, foto: X }];
  servidor.fotos.set(X, CRUDA);
  const resultado = await bajar();
  if (resultado.estado !== 'listo') throw new Error(`No se bajó: ${resultado.estado}`);
  expect(resultado.datos).toBeInstanceOf(Uint8Array);
  expect(Buffer.from(resultado.datos).equals(Buffer.from(CRUDA))).toBe(true);
  expect(servidor.pedidos.map((p) => [p.metodo, p.ruta, p.autorizacion])).toEqual([
    ['GET', `/v1/fotos/${X}`, autorizacion],
  ]);
});

it.each([
  ['foto_cambiada', MENSAJE.fotoCambiada],
  ['tope_de_fotos', MENSAJE.topeDeFotos],
])('CA-17 · 409 %s trae el producto de ahora', async (codigo, mensaje) => {
  const producto = { ...GLORIA, foto: X };
  servidor.responder('poner_foto', { status: 409, cuerpo: { codigo, mensaje, producto } });
  await expect(poner()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje, producto });
});

it.each<[Cual, number, string, string]>([
  ['poner_foto', 422, 'foto_invalida', MENSAJE.fotoInvalida],
  ['poner_foto', 503, 'sin_lugar_para_fotos', MENSAJE.sinLugarParaFotos],
  ['poner_foto', 404, 'producto_no_existe', MENSAJE.productoNoExiste],
  ['poner_foto', 401, 'sesion_cerrada', MENSAJE.sesionCerrada],
  ['quitar_foto', 503, 'no_disponible', MENSAJE.noDisponible],
  ['ver_foto', 404, 'foto_no_existe', MENSAJE.fotoNoExiste],
  ['ver_foto', 401, 'sesion_cerrada', MENSAJE.sesionCerrada],
])('CA-17 · %s con %i %s da «rechazado» con su mensaje', async (cual, status, codigo, mensaje) => {
  servidor.responder(cual, error(status, codigo, mensaje));
  await expect(LAS_TRES[cual]()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
});

it.each<[string, Cual, Respuesta]>([
  ['sin red, poner', 'poner_foto', 'sin_conexion'],
  ['sin red, quitar', 'quitar_foto', 'sin_conexion'],
  ['sin red, bajar', 'ver_foto', 'sin_conexion'],
  // Un servidor anterior a la 019 no tiene estas rutas: contesta un 404 vacío (CA-23).
  ['un servidor anterior, poner', 'poner_foto', { status: 404 }],
  ['un servidor anterior, quitar', 'quitar_foto', { status: 404 }],
  ['un servidor anterior, bajar', 'ver_foto', { status: 404 }],
  ['un producto a medias', 'poner_foto', { status: 200, cuerpo: { id: GLORIA.id } }],
])('CA-17 y CA-23 · %s: «sin_conexion», y no lanza', async (_, cual, respuesta) => {
  servidor.responder(cual, respuesta);
  await expect(LAS_TRES[cual]()).resolves.toEqual({ estado: 'sin_conexion' });
});

it.each(CUALES)('CA-17 · %s espera 10 segundos y no más', async (cual) => {
  jest.useFakeTimers();
  servidor.responder(cual, 'colgado');
  let resultado: unknown = 'esperando';
  void LAS_TRES[cual]().then((r) => {
    resultado = r;
  });
  await jest.advanceTimersByTimeAsync(9_999);
  expect(resultado).toBe('esperando');
  await jest.advanceTimersByTimeAsync(1);
  expect(resultado).toEqual({ estado: 'sin_conexion' });
});

