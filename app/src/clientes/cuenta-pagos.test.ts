// `useCuenta` con pagos y anulados (spec 011, CA-21, CA-24 y CA-25; plan.md, «Contratos»;
// contrato/valores.md, «La cuenta»). Lo usa una pantalla vacía, con los módulos de la app.
import type { MovimientoDeCuenta } from '@mi-bodega/cliente';
import { act } from 'expo-router/testing-library';

import { avanzar, expuestoEnAlgunLado, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp, correr, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { recibido } from '../tests/expo-sqlite';
import { AHORA, lasHechas, MINUTO } from '../ventas/tests/hechas';
import { irA, terminar, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { CARMEN, pintar, usarCuenta } from './tests/clientes';
import { comoViajaElPago, losPagos, unPago } from './tests/pagos';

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
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = [CARMEN];
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(delDuenoEnElCelular()).toEqual([]);
  expect(expuestoEnAlgunLado('Carmen')).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type Cuenta = ReturnType<ReturnType<typeof usarCuenta>> & { refrescar: () => void };
const abrir = () => pintar(() => usarCuenta()(CARMEN.id) as Cuenta);
type Pantalla = Awaited<ReturnType<typeof abrir>>;

/** Los que ya están en el servidor. */
const movimientos = ({ ahora }: Pantalla) =>
  ahora().movimientos.filter((m): m is MovimientoDeCuenta => !('porEnviar' in m));
const traerMas = async ({ ahora }: Pantalla) => {
  await act(() => ahora().traerMas());
  await correr();
};
const refrescar = async ({ ahora }: Pantalla) => {
  await act(() => ahora().refrescar());
  await correr();
};
/** Hace algo de la app con la pantalla a la vista. */
async function hacer<T>(que: () => Promise<T>) {
  let haciendo: Promise<T> | undefined;
  await act(() => {
    haciendo = que();
  });
  return terminar(haciendo!);
}
const sinRepetir = (deudas: number[]) => deudas.filter((d, i) => d !== deudas[i - 1]);
const deudasPintadas = ({ pintadas }: Pantalla) =>
  sinRepetir(pintadas.flatMap(({ cliente }) => (cliente ? [Number(cliente.deuda)] : [])));

/**
 * 122 movimientos: los más antiguos, en la tercera página, son un fiado de 5.00 y un pago de 10.00;
 * después, 120 fiados de 1.00. Debe 12.50 + 5.00 − 10.00 + 120.00.
 */
async function conTresPaginas() {
  const venta = servidor.otroCelularFia(CARMEN.id, 500, AHORA - 300 * MINUTO);
  const pago = servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', AHORA - 299 * MINUTO);
  for (let i = 120; i > 0; i -= 1) servidor.otroCelularFia(CARMEN.id, 100, AHORA - i * MINUTO);
  const cuenta = await abrir();
  await traerMas(cuenta);
  await traerMas(cuenta);
  expect(movimientos(cuenta)).toHaveLength(122);
  expect(movimientos(cuenta).slice(-2)).toMatchObject([
    { id: pago, tipo: 'pago', cambio: -1000, anulado: null },
    { venta_id: venta, tipo: 'fiado', cambio: 500, anulado: null },
  ]);
  expect(cuenta.ahora().cliente!.deuda).toBe(12_750);
  return { cuenta, pago, venta };
}

/** La lista empezó de nuevo; bajada hasta el final, ese está una vez y anulado. */
async function seVeAnulado(cuenta: Pantalla, cual: { id: string } | { venta_id: string }) {
  expect([movimientos(cuenta).length, cuenta.ahora().hayMas]).toEqual([50, true]);
  await traerMas(cuenta);
  await traerMas(cuenta);
  const todos = movimientos(cuenta);
  expect([todos.length, new Set(todos.map((m) => m.id)).size]).toEqual([122, 122]);
  const suyo = todos.filter((m) =>
    'id' in cual ? m.id === cual.id : m.venta_id === cual.venta_id,
  );
  expect(suyo).toMatchObject([{ anulado: expect.any(Number) as number }]);
}

describe('CA-25 · se anula algo de la tercera página', () => {
  it('un pago, desde aquí', async () => {
    const { cuenta, pago } = await conTresPaginas();
    await expect(hacer(() => losPagos().anularUnPago(pago))).resolves.toMatchObject({
      estado: 'anulado',
    });
    await refrescar(cuenta);
    expect(cuenta.ahora().cliente!.deuda).toBe(13_750);
    await seVeAnulado(cuenta, { id: pago });
  });

  it('un fiado, desde aquí', async () => {
    const { cuenta, venta } = await conTresPaginas();
    await expect(hacer(() => lasHechas().anular(venta))).resolves.toMatchObject({
      estado: 'anulada',
    });
    await refrescar(cuenta);
    expect(cuenta.ahora().cliente!.deuda).toBe(12_250);
    await seVeAnulado(cuenta, { venta_id: venta });
  });

  it('un pago, desde otro celular: se sabe con la bajada', async () => {
    const { cuenta, pago } = await conTresPaginas();
    servidor.otroCelularAnulaPago(pago);
    await avanzar(31_000);
    expect(cuenta.ahora().cliente!.deuda).toBe(13_750);
    await seVeAnulado(cuenta, { id: pago });
  });

  it('un fiado, desde otro celular', async () => {
    const { cuenta, venta } = await conTresPaginas();
    servidor.otroCelularAnula(venta);
    await avanzar(31_000);
    expect(cuenta.ahora().cliente!.deuda).toBe(12_250);
    await seVeAnulado(cuenta, { venta_id: venta });
  });

  it('una página pedida antes de anular, que llega después, no lo devuelve como si valiera', async () => {
    const venta = servidor.otroCelularFia(CARMEN.id, 500, AHORA - 300 * MINUTO);
    const pago = servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', AHORA - 299 * MINUTO);
    for (let i = 60; i > 0; i -= 1) servidor.otroCelularFia(CARMEN.id, 100, AHORA - i * MINUTO);
    const cuenta = await abrir();
    const deAntes = servidor.cuentaDe(CARMEN.id, movimientos(cuenta).at(-1)!.id);
    const soltar = servidor.retener('ver_cuenta');
    await traerMas(cuenta);
    await hacer(() => losPagos().anularUnPago(pago));
    await refrescar(cuenta);
    soltar(deAntes);
    await correr();
    expect(movimientos(cuenta)).toHaveLength(50);
    await traerMas(cuenta);
    expect(movimientos(cuenta).slice(-2)).toMatchObject([
      { id: pago, anulado: expect.any(Number) as number },
      { venta_id: venta, anulado: null },
    ]);
  });
});

describe('`refrescar`', () => {
  it('si nada cambió, no se pierden las páginas que ya se veían', async () => {
    const { cuenta } = await conTresPaginas();
    const pedidas = servidor.paginasDeCuenta().length;
    await refrescar(cuenta);
    expect(servidor.paginasDeCuenta().slice(pedidas)).toEqual([null]);
    expect(movimientos(cuenta)).toHaveLength(122);
  });

  it('CA-24 · después de anotar, el pago está en la lista con su redondeo, y la deuda no salta', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 857 }];
    const cuenta = await abrir();
    const pago = unPago(1, CARMEN, 850);
    await expect(hacer(() => losPagos().anotarPago(pago))).resolves.toMatchObject({
      estado: 'anotado',
    });
    await refrescar(cuenta);
    await avanzar(31_000);
    expect(movimientos(cuenta)).toMatchObject([
      { id: pago.id, tipo: 'pago', cambio: -850, redondeo: 7, medio: 'efectivo', anulado: null },
    ]);
    expect(deudasPintadas(cuenta)).toEqual([857, 0]);
    // Los movimientos viven solo mientras se ven.
    expect(recibido.filter((orden) => orden.includes(pago.id))).toEqual([]);
  });
});

describe('CA-21 · un pago sin confirmar', () => {
  const DIEZ = unPago(1, CARMEN, 1000);
  const enDuda = () => losPagos().pagoEnDuda(CARMEN.id);

  it('deja de estar en duda si aparece en la cuenta', async () => {
    const cuenta = await abrir();
    servidor.responder('registrar_pago', 'se_pierde');
    await hacer(() => losPagos().anotarPago(DIEZ));
    expect(enDuda()).toEqual(DIEZ);
    await refrescar(cuenta);
    expect(movimientos(cuenta)).toMatchObject([{ id: DIEZ.id }]);
    expect(enDuda()).toBeNull();
    expect(cuenta.ahora().cliente!.deuda).toBe(250);
  });

  it('aunque ya lo hayan anulado', async () => {
    const cuenta = await abrir();
    servidor.responder('registrar_pago', 'se_pierde');
    await hacer(() => losPagos().anotarPago(DIEZ));
    servidor.otroCelularAnulaPago(DIEZ.id);
    await refrescar(cuenta);
    expect(enDuda()).toBeNull();
  });

  it('si no aparece, sigue: todavía hay que terminarlo', async () => {
    const cuenta = await abrir();
    servidor.responder('registrar_pago', 'sin_conexion');
    await hacer(() => losPagos().anotarPago(DIEZ));
    // Otro pago suyo no aclara nada de este.
    servidor.yaPago(CARMEN.id, unPago(2, CARMEN, 100).id, comoViajaElPago(unPago(2, CARMEN, 100)));
    await refrescar(cuenta);
    expect(movimientos(cuenta)).toHaveLength(1);
    expect(enDuda()).toEqual(DIEZ);
  });
});
