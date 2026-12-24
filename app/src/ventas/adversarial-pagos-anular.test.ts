// Ataques a anular un fiado que ya tiene pagos, sin pantallas (spec 011, A1; CA-9, CA-11, CA-24 y
// CA-28): que la deuda baje dos veces o ninguna, y que la app hable de devolver dinero.
import type { Cliente } from '@mi-bodega/cliente';

import {
  avanzar,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { centimos, saldo } from '../calculo';
import { CARMEN, deudaVista, JULIO, LUCIA } from '../clientes/tests/clientes';
import { unPago } from '../clientes/tests/pagos';
import { correr } from '../productos/tests/catalogo';
import { AHORA, MINUTO, unDetalle } from './tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import {
  CO_01_COMPLETO,
  confirmada,
  fiadoA,
  irA,
  LECHE,
  llevar,
  terminar,
  TIENDA_POR_KILO,
} from './tests/ventas';
import { avisosDeUnFiado, devuelve, habiaQueDevolver } from './textos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
/** No debe nada: lo que se vea es de lo que pasa aquí. */
const ROSA: Cliente = { ...LUCIA, deuda: 0, ultima_vez: null };

beforeEach(async () => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = [CARMEN, JULIO, ROSA];
  app = await encenderEntera();
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado('Lucía')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const deuda = () => deudaVista(app, ROSA);
const enElServidor = () => servidor.cliente(ROSA.id).deuda;
const leches = () => app.catalogo.verCatalogo().productos.find((p) => p.id === LECHE.id)!.stock;
const anular = (id: string) => terminar(app.hechas.anular(id));
async function fiarle() {
  await llevar(app.ventas, ...CO_01_COMPLETO);
  return confirmada(app.ventas, fiadoA(ROSA));
}
const filas = (tipo: string) => servidor.cuentas(ROSA.id).filter((m) => m.tipo === tipo).length;

it('pagar, anular el pago y anular el fiado, cada respuesta perdida y repetida tras morir la app: queda en 0', async () => {
  const id = await fiarle();
  const pago = unPago(1, ROSA, 1000);
  const PASOS: ['registrar_pago' | 'anular_venta' | 'anular_pago', () => Promise<unknown>, number][] = [
    ['registrar_pago', () => terminar(app.pagos.anotarPago(pago)), 700],
    ['anular_venta', () => anular(id), -1000],
    ['anular_pago', () => terminar(app.pagos.anularUnPago(pago.id)), 0],
  ];
  for (const [ruta, hacer, queda] of PASOS) {
    servidor.responder(ruta, 'se_pierde', NO_DISPONIBLE);
    await expect(hacer()).resolves.toEqual({ estado: 'sin_conexion' });
    await hacer();
    app = await reencenderEntera(app);
    await expect(hacer()).resolves.toMatchObject({ cliente: { deuda: queda } });
    expect([ruta, deuda(), enElServidor()]).toEqual([ruta, queda, queda]);
  }
  await avanzar(MINUTO);
  // Repetir el primero no revive nada.
  await expect(PASOS[0]![1]()).resolves.toMatchObject({ estado: 'ya_anulado' });
  await anular(id);
  expect([deuda(), leches(), filas('pago'), filas('fiado'), filas('anulacion')]).toEqual([0, 24, 1, 1, 2]);
});

it('otro celular lo anula cuando este todavía cree que falta enviarlo, con un pago ya hecho: a favor, una vez', async () => {
  servidor.responder('vender', 'se_pierde', ...Array<Respuesta>(6).fill(NO_DISPONIBLE));
  const id = await fiarle();
  await expect(terminar(app.pagos.anotarPago(unPago(1, ROSA, 1000)))).resolves.toMatchObject({
    estado: 'anotado', cliente: { deuda: 700 },
  });
  servidor.otroCelularAnula(id);
  // Aquí sigue en la cola: ni la anula otra vez ni manda devolver nada.
  await expect(anular(id)).resolves.toEqual({
    estado: 'fallo',
    mensaje: 'Este fiado todavía no llegó a internet. Lo podrás anular cuando llegue.',
  });
  await avanzar(200_000);
  expect(app.ventas.verVentas()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  expect([deuda(), enElServidor(), leches()]).toEqual([-1000, -1000, 24]);
  expect([filas('fiado'), filas('anulacion')]).toEqual([1, 1]);
});

it('ningún texto de un fiado manda devolver dinero, deba lo que deba y se sepa o no quién es', () => {
  const fiada = unDetalle({ pago: fiadoA(ROSA), total: 1700 });
  for (const debe of [-1000, 0, 700, 1699, 1700, 2950, undefined]) {
    const textos = [
      devuelve(fiada),
      devuelve(fiada, 'Doña Rosa'),
      habiaQueDevolver(fiada),
      ...avisosDeUnFiado(centimos(1700), debe === undefined ? debe : saldo(debe)),
    ];
    expect(textos).toContain('No le devuelvas dinero.');
    const mandan = textos.filter((t) => t !== 'No le devuelvas dinero.' && /devol|devuel|dale|entrega/i.test(t));
    expect([debe, mandan]).toEqual([debe, []]);
  }
});
