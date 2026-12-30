// CA-20 en la app (spec 023; contrato/valores.md, «Anular»): la compra que se anula deja de estar pendiente en
// «Llegó más», también si la anuló otro celular y este se entera al anularla otra vez o al completarla. Que la
// anule este mismo celular está en `adversarial-compras.test.tsx`.
//
// Repetir la llegada no lo dice: el servidor contesta 200 igual, y a propósito (CA-22).
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { avanzar, escribir, prepararCelular } from '../acceso/tests/apoyo';
import { MENSAJE_GASTO } from '../acceso/tests/gastos';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { GASEOSA, idDeRuta, PAN } from '../productos/tests/stock';
import { abrirCon } from '../resumen/tests/apoyo';
import { dice } from '../ventas/tests/anular';
import { HOY } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import { abrirCompra, C, lado, lasCompras, preguntarSiAnula, tocarY } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.resumen = elMartes();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ir = async (ruta: string) => {
  await act(() => router.navigate(ruta));
  await avanzar(500);
};
const llegadas = () => servidor.de('recibir_mercaderia_dueno').map(idDeRuta);

/** Llegan 50 de ese, y la respuesta se pierde: queda pendiente. Da su identificador. */
async function quedaPendiente(id: string) {
  await ir(`/llegada/${id}`);
  await escribir('¿Cuánto llegó?', '50');
  servidor.responder('recibir_mercaderia_dueno', 'se_pierde');
  await tocarY('Sumar 50 al stock');
  await tocarY('Cerrar');
  return llegadas().at(-1)!;
}

/** Vuelve a «Llegó más» de ese producto y lo suma. Da el identificador que salió. */
async function otraVez(id: string) {
  await ir(`/producto/${id}`);
  await ir(`/llegada/${id}`);
  await escribir('¿Cuánto llegó?', '50');
  await tocarY('Sumar 50 al stock');
  await avanzar(500);
  return llegadas().at(-1)!;
}

/** Los panes quedaron pendientes y se ven en «Compras», sin lo pagado. */
async function conPanesPendientes() {
  await abrirCon(servidor, `/producto/${PAN.id}`, HOY, [PAN, GASEOSA]);
  const id = await quedaPendiente(PAN.id);
  const compra = { ...lasCompras()[0]!, id, producto_id: PAN.id, pagado: null };
  servidor.comprasDelDueno = [compra];
  return compra;
}

async function abrirLosPanes() {
  await ir('/gastos');
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
}

it('la anuló otro celular, y este se entera al anularla: anotarla es otra llegada', async () => {
  const compra = await conPanesPendientes();
  await abrirLosPanes();
  servidor.comprasAnuladas.set(compra.id, { compra, resto: true });
  await preguntarSiAnula();
  await tocarY(C.si);
  expect(servidor.de('anular_compra')).toHaveLength(1);
  expect(await otraVez(PAN.id)).not.toBe(compra.id);
});

it('la anuló otro celular, y este se entera al completarla: anotarla es otra llegada', async () => {
  const compra = await conPanesPendientes();
  await abrirLosPanes();
  servidor.comprasAnuladas.set(compra.id, { compra, resto: true });
  servidor.comprasDelDueno = [];
  await escribir(C.cuanto, '10');
  await tocarY(C.guardar);
  dice(MENSAJE_GASTO.compraAnulada);
  expect(await otraVez(PAN.id)).not.toBe(compra.id);
});

it('anular una no olvida lo pendiente de otro producto, ni otra llegada del mismo', async () => {
  const compra = await conPanesPendientes();
  const deGaseosa = await quedaPendiente(GASEOSA.id);
  // La que se anula es otra compra de pan: la pendiente sigue siendo la misma.
  servidor.comprasDelDueno = [{ ...compra, id: lasCompras()[0]!.id, cantidad: 1 }];
  await abrirLosPanes();
  await preguntarSiAnula();
  await tocarY(C.si);
  expect(servidor.comprasAnuladas.size).toBe(1);
  expect(await otraVez(PAN.id)).toBe(compra.id);
  expect(await otraVez(GASEOSA.id)).toBe(deGaseosa);
});

it('si no se sabe si se anuló, la llegada sigue pendiente', async () => {
  const compra = await conPanesPendientes();
  await abrirLosPanes();
  await preguntarSiAnula();
  servidor.responder('anular_compra', 'sin_conexion');
  await tocarY(C.si);
  dice(C.sinRespuesta);
  await tocarY(C.no);
  expect(await otraVez(PAN.id)).toBe(compra.id);
});
