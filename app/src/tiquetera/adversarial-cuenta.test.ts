// Ataques a la fila de impresión con dos bodegas en el mismo celular (spec 028, A1): lo de una no
// sale ni se cuenta en la otra. Con la sesión y las ventas de verdad.
import type { SesionAbierta } from '@mi-bodega/cliente';

import { almacen, avanzar, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { AJENA, correr } from '../productos/tests/catalogo';
import {
  CO_01_COMPLETO,
  efectivo,
  llevar,
  terminar,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import {
  type App,
  type Bluetooth,
  crearBluetooth,
  encenderConSesion,
  laVenta,
  mandadas,
  muchoDespues,
  TARDA,
  tocarImprimir,
  yaElegida,
} from './tests/tiquetera';

jest.mock(
  'expo-secure-store',
  () =>
    jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
      .almacenSeguro,
);
jest.mock(
  'expo-crypto',
  () => jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let bluetooth: Bluetooth;
let app: App;
beforeEach(async () => {
  jest.useFakeTimers();
  jest.setSystemTime(Date.parse('2026-12-22T10:42:00-05:00'));
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  bluetooth = crearBluetooth();
  yaElegida({ siempre: true });
  app = await encenderConSesion(bluetooth);
  servidor.cortado = true;
});
afterEach(async () => {
  servidor.cortado = false;
  await correr();
  app.matar();
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Lo que hace «Ingresar» cuando el servidor acepta, y la primera pantalla después. */
async function entrarCon(sesion: SesionAbierta) {
  await app.sesion.guardarSesion(sesion, '900 000 002');
  void app.catalogo.abrirCatalogo(sesion, app.ventas.abrirVentas(sesion));
  await correr();
}

it('entrar con otra bodega sin haber salido (`mibodega://ingreso`): no sale ni se avisa nada de la anterior', async () => {
  bluetooth.pasa = 'no_conecta';
  tocarImprimir(app, 1);
  await avanzar(TARDA + 100);
  bluetooth.pasa = 'contesta';
  [2, 3].forEach((n) => tocarImprimir(app, n));
  await correr();
  await entrarCon(AJENA);
  await muchoDespues();
  // La 2 ya estaba en la tiquetera; la 3 esperaba.
  expect({
    mandadas: mandadas(bluetooth),
    avisos: await app.impresiones(),
  }).toEqual({
    mandadas: ['Venta 1', 'Venta 2'],
    avisos: [],
  });
});

it('el servidor cierra la sesión mientras se guarda una venta: su papel no deja aviso a quien entra después', async () => {
  bluetooth.pasa = 'no_conecta';
  await llevar(app.ventas, ...CO_01_COMPLETO);
  // Como en «Cobrar»: el papel se pide cuando la venta termina de guardarse.
  const cobro = app.ventas.confirmar(efectivo(2000)).then((resultado) => {
    if (resultado !== 'fallo') app.imprimir.imprimirAlCobrar(resultado.id, laVenta(1));
    return resultado;
  });
  const cierre = app.sesion.olvidarSesion(TOKEN, 'servidor');
  await expect(terminar(cierre)).resolves.toBe('borrada');
  await expect(terminar(cobro)).resolves.toHaveProperty('id');
  expect(almacen.has('sesion')).toBe(false);
  await entrarCon(AJENA);
  await muchoDespues();
  await expect(app.impresiones()).resolves.toEqual([]);
});
