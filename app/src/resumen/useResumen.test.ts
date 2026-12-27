// `useResumen` y `algoCambio` (spec 015, plan.md, «Contratos»; contrato/valores.md, «En el celular»):
// cuándo se pide el resumen, cuándo se olvida y qué se hace con lo que llega tarde (CA-16, CA-17,
// CA-19 y CA-21). Lo usa una pantalla vacía; lo que se ve, en `pantalla.test.tsx` e `inicio.test.tsx`.
import type { Resultado, ResumenDueno, SesionAbierta } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  uuid,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { losRecados, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { conHoy, elMartes } from '../acceso/tests/resumen';
import { cerrarApp, correr, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { CARMEN } from '../clientes/tests/clientes';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { HOY } from '../ventas/tests/pantallas';
import {
  GASEOSA,
  irA,
  laVenta,
  LECHE,
  llenar,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';
import { pedidos } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

type ElResumen = {
  cifras: {
    resumen: ResumenDueno['resumen'];
    ganancias: Omit<ResumenDueno, 'resumen'> | null;
  } | null;
  estado: 'cargando' | 'listo' | 'sin_conexion';
  refrescar: () => void;
};
/** `resumen/useResumen.ts`. */
const usarResumen = () =>
  jest.requireActual<{ useResumen: () => ElResumen }>('./useResumen').useResumen;
/** `resumen/resumen.ts`. */
const elModulo = () => jest.requireActual<{ algoCambio: () => void }>('./resumen');
const lasHechas = () =>
  jest.requireActual<typeof import('../ventas/hechas')>('../ventas/hechas');
const losPagos = () =>
  jest.requireActual<typeof import('../clientes/pagos')>('../clientes/pagos');

let servidor: ReturnType<typeof prepararCelular>;
let ultimo: ElResumen;
/** Lo que se vio en cada pintada: con qué «hoy» y con cuánto vendido. */
let vistos: (number | null)[];
/** Si el celular sabe que no hay internet, cada vez que cambió: para ver que la señal se fue y volvió. */
let sinRed: boolean[];
let motivos: (string | undefined)[];
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
  vistos = [];
  sinRed = [];
  motivos = [];
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Pantalla() {
  const { sinInternet } = useCatalogo();
  if (sinInternet !== sinRed.at(-1)) sinRed.push(sinInternet);
  ultimo = usarResumen()();
  vistos.push(ultimo.cifras?.resumen.de_hoy.vendido ?? null);
  return null;
}
function Ingreso() {
  motivos.push(losRecados().useRecado('cierre'));
  return null;
}
async function abrir() {
  const app = await renderRouter({
    index: Pantalla,
    otra: Pantalla,
    vacia: () => null,
    ingreso: Ingreso,
  });
  await correr();
  await avanzar(500);
  return app;
}
/** Sale a una pantalla sin resumen y vuelve: «al mostrar cualquiera de las dos». */
async function salirYVolver() {
  await act(() => router.push('/vacia'));
  await avanzar(100);
  await act(() => router.back());
  await avanzar(500);
}
const delDueno = () => pedidos(servidor)[0];
const deTodos = () => pedidos(servidor)[1];
const vendidoHoy = () => ultimo.cifras?.resumen.de_hoy.vendido;

describe('al mostrarlo', () => {
  it('pide la ruta del dueño, y entrega el resumen y sus ganancias aparte', async () => {
    const soltar = servidor.retener('ver_resumen_dueno');
    await abrir();
    expect(ultimo).toMatchObject({ cifras: null, estado: 'cargando' });
    soltar('normal');
    await avanzar(500);
    const { resumen, ...ganancias } = elMartes();
    expect(ultimo.estado).toBe('listo');
    expect(ultimo.cifras).toEqual({ resumen, ganancias });
    expect(pedidos(servidor)).toEqual([1, 0]);
  });

  it('CA-17 · otra pantalla usa la misma respuesta, sin pedir otra vez', async () => {
    await abrir();
    await act(() => router.push('/otra'));
    await avanzar(500);
    expect(vendidoHoy()).toBe(5750);
    expect(delDueno()).toBe(1);
  });

  it('una vez por minuto como máximo', async () => {
    await abrir();
    await avanzar(50_000);
    await salirYVolver();
    expect(delDueno()).toBe(1);
    await avanzar(11_000);
    // Con la pantalla quieta no se pide solo.
    expect(delDueno()).toBe(1);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('al volver a la app, también una vez por minuto', async () => {
    await abrir();
    await volverDelFondo(30);
    expect(delDueno()).toBe(1);
    await volverDelFondo(61);
    expect(delDueno()).toBe(2);
  });

  it('`refrescar` («Probar de nuevo») no espera el minuto; dos toques hacen un pedido', async () => {
    await abrir();
    const soltar = servidor.retener('ver_resumen_dueno');
    await act(() => {
      ultimo.refrescar();
      ultimo.refrescar();
    });
    await avanzar(100);
    expect(delDueno()).toBe(2);
    servidor.resumen = conHoy({ vendido: 6200, ventas: 6 });
    soltar('normal');
    await avanzar(500);
    expect(vendidoHoy()).toBe(6200);
  });

  it('CA-18 · si falla, quedan las cifras de antes y dice `sin_conexion`', async () => {
    await abrir();
    servidor.resumen = null;
    await avanzar(61_000);
    await salirYVolver();
    expect(ultimo).toMatchObject({ estado: 'sin_conexion' });
    expect(vendidoHoy()).toBe(5750);
  });

  it('CA-18 · sin señal y sin cifras; al volver la señal se pide solo', async () => {
    servidor.cortado = true;
    await abrir();
    expect(ultimo).toMatchObject({ cifras: null, estado: 'sin_conexion' });
    await avanzar(5 * 60_000);
    const antes = delDueno();
    expect(antes).toBe(1);
    servidor.cortado = false;
    await avanzar(61_000);
    expect(ultimo.estado).toBe('listo');
    expect(vendidoHoy()).toBe(5750);
    expect(delDueno()).toBe(antes + 1);
  });

  // valores.md, «En el celular», como las marcadas de la 014. El celular nota la señal al reintentar su
  // lista, cada 30 segundos: en los dos casos todo pasa antes del minuto.
  it('CA-18 · vuelve la señal antes del minuto y el último pedido falló: se pide una vez más', async () => {
    servidor.cortado = true;
    await abrir();
    await avanzar(5_000);
    expect(delDueno()).toBe(1);
    servidor.cortado = false;
    await avanzar(40_000);
    expect(sinRed.slice(-2)).toEqual([true, false]);
    expect(delDueno()).toBe(2);
    expect(ultimo.estado).toBe('listo');
    expect(vendidoHoy()).toBe(5750);
  });

  it('CA-17 · vuelve la señal antes del minuto y el último salió bien: no se pide', async () => {
    await abrir();
    await avanzar(5_000);
    servidor.cortado = true;
    // Al volver a la app, la lista nota que no hay señal; el resumen todavía no toca.
    await volverDelFondo(1);
    servidor.cortado = false;
    await avanzar(40_000);
    expect(sinRed.slice(-2)).toEqual([true, false]);
    expect(delDueno()).toBe(1);
    expect(vendidoHoy()).toBe(5750);
  });
});

describe('CA-16 · quien no es el dueño', () => {
  it('con 403 pide la de todos, queda sin ganancias y no vuelve a pedir la del dueño', async () => {
    servidor.esVendedor = true;
    await abrir();
    expect(ultimo.estado).toBe('listo');
    expect(ultimo.cifras).toEqual({ resumen: elMartes().resumen, ganancias: null });
    expect(servidor.resumenes()).toEqual(['ver_resumen_dueno', 'ver_resumen']);
    await avanzar(61_000);
    await salirYVolver();
    await act(() => ultimo.refrescar());
    await avanzar(500);
    expect(pedidos(servidor)).toEqual([1, 3]);
  });

  it('sin señal no lo deja como vendedor', async () => {
    servidor.responder('ver_resumen_dueno', 'sin_conexion');
    await abrir();
    expect(deTodos()).toBe(0);
    await act(() => ultimo.refrescar());
    await avanzar(500);
    expect(pedidos(servidor)).toEqual([2, 0]);
    expect(ultimo.cifras?.ganancias?.de_hoy.ganancia).toBe(1425);
  });

  it('en la sesión siguiente se pide otra vez la del dueño', async () => {
    servidor.esVendedor = true;
    await abrir();
    servidor.esVendedor = false;
    await entraOtra();
    await salirYVolver();
    expect(delDueno()).toBe(2);
    expect(ultimo.cifras?.ganancias?.de_hoy.ganancia).toBe(1425);
  });
});

const NUEVA: SesionAbierta = { ...SESION, token: OTRO_TOKEN };
async function entraOtra() {
  almacen.set('sesion', JSON.stringify(NUEVA));
  await act(() => void laVenta().abrirVentas(NUEVA));
  await correr();
  await avanzar(500);
}

describe('CA-21 · al cambiar de cuenta', () => {
  it('no queda ninguna cifra de la anterior', async () => {
    await abrir();
    expect(vendidoHoy()).toBe(5750);
    servidor.resumen = null;
    vistos = [];
    await entraOtra();
    expect(ultimo.cifras).toBeNull();
    // Ni una pintada con lo de la otra cuenta.
    expect(vistos.filter((v) => v !== null)).toEqual([]);
  });

  it('la respuesta del dueño que llega tras entrar otro se descarta', async () => {
    const soltar = servidor.retener('ver_resumen_dueno');
    await abrir();
    servidor.resumen = null;
    await entraOtra();
    soltar({ status: 200, cuerpo: elMartes() });
    await avanzar(500);
    expect(ultimo.cifras).toBeNull();
  });

  it('un 403 de la anterior que llega tarde no deja a la nueva sin ganancia', async () => {
    const soltar = servidor.retener('ver_resumen_dueno');
    await abrir();
    await entraOtra();
    soltar(error(403, 'solo_dueno', MENSAJE.soloDueno));
    await avanzar(500);
    await salirYVolver();
    expect(deTodos()).toBe(0);
    expect(ultimo.cifras?.ganancias?.de_hoy.ganancia).toBe(1425);
  });

  it.each(['ver_resumen_dueno', 'ver_resumen'] as const)(
    'con la sesión cerrada (%s), a «Ingreso» con el mensaje del servidor y sin cifras',
    async (operacion) => {
      servidor.esVendedor = operacion === 'ver_resumen';
      servidor.responder(operacion, error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
      const app = await abrir();
      expect(app.getPathname()).toBe('/ingreso');
      expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
      expect(almacen.has('sesion')).toBe(false);
      expect(vistos.filter((v) => v !== null)).toEqual([]);
    },
  );
});

describe('CA-19 · cambió el día en el celular', () => {
  /** Las 11:59:30 p. m. del 22 en Lima, y el 23 pasada la medianoche. */
  const ANTES = Date.parse('2026-12-23T04:59:30Z');
  const DESPUES = Date.parse('2026-12-23T05:00:05Z');

  it('las cifras de ayer se olvidan y se pide otra vez, sin esperar el minuto', async () => {
    irA(ANTES);
    await abrir();
    expect(vendidoHoy()).toBe(5750);
    jest.setSystemTime(DESPUES);
    servidor.resumen = conHoy({ desde: '2026-12-23', vendido: 450, ventas: 1 });
    await salirYVolver();
    expect(delDueno()).toBe(2);
    expect(vendidoHoy()).toBe(450);
  });

  it('sin señal no quedan las de ayer', async () => {
    irA(ANTES);
    await abrir();
    jest.setSystemTime(DESPUES);
    servidor.cortado = true;
    await volverDelFondo(1);
    expect(ultimo).toMatchObject({ cifras: null, estado: 'sin_conexion' });
  });

  it('la que se pidió ayer y llega hoy no se muestra como de hoy', async () => {
    irA(ANTES);
    const soltar = servidor.retener('ver_resumen_dueno');
    await abrir();
    jest.setSystemTime(DESPUES);
    servidor.resumen = null;
    soltar({ status: 200, cuerpo: elMartes() });
    await avanzar(500);
    await salirYVolver();
    expect(ultimo.cifras).toBeNull();
  });
});

describe('CA-17 · algo cambió: no se espera el minuto', () => {
  it('`algoCambio` (lo llamará también la 016); sin cambios, sí se espera', async () => {
    await abrir();
    await salirYVolver();
    expect(delDueno()).toBe(1);
    await act(() => elModulo().algoCambio());
    await salirYVolver();
    expect(delDueno()).toBe(2);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('una venta de este celular que entró', async () => {
    await abrir();
    await llenar(laVenta(), [LECHE, 1]);
    await act(() => void laVenta().confirmar(YAPE));
    await avanzar(1000);
    expect(servidor.ventas()).toHaveLength(1);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('anular una venta', async () => {
    servidor.otroCelularVende(GASEOSA.id, 1);
    const id = servidor.ventas()[0]!.id;
    await abrir();
    await act(() => void lasHechas().anular(id));
    await avanzar(1000);
    expect(servidor.anulaciones()).toHaveLength(1);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('abrir una que ya estaba anulada pide una vez, no cada vez que se abre', async () => {
    servidor.otroCelularVende(GASEOSA.id, 1);
    const id = servidor.ventas()[0]!.id;
    servidor.otroCelularAnula(id);
    await abrir();
    await act(() => void lasHechas().abrirVenta(id));
    await avanzar(1000);
    await salirYVolver();
    expect(delDueno()).toBe(2);
    await act(() => void lasHechas().abrirVenta(id));
    await avanzar(1000);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('cobrar un fiado', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    servidor.otroCelularFia(CARMEN.id, 1700);
    await abrir();
    let anotado: Resultado<unknown> | { estado: string } | undefined;
    await act(() => {
      void losPagos()
        .anotarPago({ id: uuid(123), cliente: CARMEN.id, monto: 1000 as never, medio: 'efectivo' })
        .then((r) => (anotado = r));
    });
    await avanzar(1000);
    expect(anotado?.estado).toBe('anotado');
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });

  it('anular un pago', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    servidor.otroCelularFia(CARMEN.id, 1700);
    const pago = servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo');
    await abrir();
    await act(() => void losPagos().anularUnPago(pago));
    await avanzar(1000);
    expect(servidor.cuentas(CARMEN.id).some((m) => m.anula === pago)).toBe(true);
    await salirYVolver();
    expect(delDueno()).toBe(2);
  });
});

describe('CA-17 · con ventas en la cola se espera a que termine el envío', () => {
  it('50 ventas, un solo pedido, y después de la última', async () => {
    escribirVentasDeLa006({ cola: colaDe(50, GASEOSA, HOY) });
    const soltar = servidor.retener('vender');
    await abrir();
    expect(delDueno()).toBe(0);
    soltar('normal');
    await avanzar(5_000);
    expect(servidor.ventas()).toHaveLength(50);
    expect(delDueno()).toBe(1);
    const orden = servidor.pedidos.map((p) => p.operacion);
    expect(orden.lastIndexOf('ver_resumen_dueno')).toBeGreaterThan(orden.lastIndexOf('vender'));
  });

  it('vendidas sin señal con las cifras ya puestas: al volver, un pedido más', async () => {
    await abrir();
    servidor.cortado = true;
    for (let i = 0; i < 5; i += 1) {
      await llenar(laVenta(), [LECHE, 1]);
      await act(() => void laVenta().confirmar(YAPE));
      await avanzar(100);
    }
    expect(delDueno()).toBe(1);
    servidor.cortado = false;
    await avanzar(61_000);
    expect(servidor.ventas()).toHaveLength(5);
    expect(delDueno()).toBe(2);
  });

  it('una trabada no deja al resumen sin pedirse', async () => {
    const cola = colaDe(2, GASEOSA, HOY - 120_000);
    servidor.trabadas.add(cola[0]!.id);
    escribirVentasDeLa006({ cola });
    await abrir();
    await avanzar(12_000);
    expect(laVenta().verVentas().porEnviar).toHaveLength(1);
    expect(delDueno()).toBeGreaterThanOrEqual(1);
    expect(vendidoHoy()).toBe(5750);
  });
});
