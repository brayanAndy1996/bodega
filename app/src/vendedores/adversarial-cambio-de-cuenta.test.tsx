// Spec 023, ataque a los vendedores (A1) · cambiar de cuenta en el mismo celular con pedidos en camino, y lo que
// queda de cada uno. Las metas: que un vendedor no vea un costo, que el código, el PIN o el token del dueño no
// queden donde no deben, y que ninguna venta se pierda.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  BODEGA,
  expuestoEnAlgunLado,
  llenarIngreso,
  prepararCelular,
  TOKEN,
  tocar,
} from '../acceso/tests/apoyo';
import { conHoy } from '../acceso/tests/resumen';
import { EL_28, LOS_VENDEDORES, MARIA, MENSAJE_VENDEDOR } from '../acceso/tests/vendedores';
import { rastrosDe } from '../clientes/tests/clientes';
import { cerrarApp, delDuenoEnElCelular } from '../productos/tests/catalogo';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { unaMarcada } from '../ventas/tests/marcadas';
import { arrancar, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { GASEOSA, irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  agregando,
  clavesCon,
  CODIGO,
  dondeQueda,
  llenarVendedor,
  PIN,
  type Servidor,
  T,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const LARGA_MS = 120_000;
let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
  servidor.vendedores = LOS_VENDEDORES;
  servidor.productos = TIENDA_POR_KILO;
  servidor.ponerCosto(LECHE.id, 987654, 8);
  const resumen = conHoy({}, 87654);
  servidor.resumen = { ...resumen, de_hoy: { ...resumen.de_hoy, gastos: 76543 } };
  servidor.marcadas = [unaMarcada(1)];
  servidor.gastos = [
    { id: MARIA.id, concepto: 'Luz de Topacio', monto: 6543, fecha: '2026-12-20' },
  ];
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const MONTOS = [987654, 123457, 87654, 76543, 6543];
const LEIDOS = ['9876.54', '1234.57', '876.54', '765.43', '65.43', 'Topacio', 'Maximiliano'];

const ir = async (ruta: string) => {
  await act(() => router.navigate(ruta));
  await avanzar(500);
};

async function entraMaria() {
  await llenarIngreso(MARIA.celular, '135790');
  await tocar('Ingresar');
  await avanzar(1000);
}

function nadaDelDueno() {
  for (const dato of LEIDOS) expect(expuestoEnAlgunLado(dato)).toEqual([]);
  expect(delDuenoEnElCelular([...MONTOS, ...LEIDOS])).toEqual([]);
  expect(rastrosDe(...LEIDOS, ...MONTOS.map(String))).toEqual([]);
}

/** `[operación, pantalla que la pide, su ruta]`. */
const EN_CAMINO = [
  ['ver_producto_dueno', `/producto/${LECHE.id}`, `/v1/dueno/productos/${LECHE.id}`],
  ['ver_resumen_dueno', '/resumen', '/v1/dueno/resumen'],
  ['ver_gastos', '/gastos', '/v1/dueno/gastos?mes=2026-12'],
  ['ver_vendedores', '/vendedores', '/v1/dueno/vendedores'],
] as const;

/** Lo que el servidor le contestaría ahora al dueño. */
async function loQueDiria(ruta: string) {
  const { origin } = new URL(servidor.pedidos[0]!.url);
  const r = await fetch(origin + ruta, { headers: { Authorization: `Bearer ${TOKEN}` } });
  expect(r.status).toBe(200);
  return { status: 200, cuerpo: (await r.json()) as unknown };
}

describe('la respuesta al dueño llega con María ya adentro', () => {
  it.each(EN_CAMINO.flatMap((c) => [[...c, true] as const, [...c, false] as const]))(
    '%s en %s: no la ve ni queda en el celular (%s; él salió: %s)',
    async (operacion, pantalla, ruta, salio) => {
      const app = await abrirComoDueno(servidor, { ruta: '/inicio' });
      const respuesta = await loQueDiria(ruta);
      const soltar = servidor.retener(operacion);
      const antes = servidor.de(operacion).length;
      // El resumen se pide una vez por minuto como máximo.
      await avanzar(61_000);
      await ir(pantalla);
      expect(servidor.de(operacion).length).toBeGreaterThan(antes);
      if (salio) {
        await ir('/ajustes');
        await pulsar('Salir');
        await avanzar(1000);
        await tocar('Ya tengo cuenta');
      } else {
        await ir('/ingreso');
      }
      await entraMaria();
      expect(app.getPathname()).toBe('/inicio');
      servidor.pedidos.splice(0);
      soltar(respuesta);
      await avanzar(1000);
      nadaDelDueno();
      for (const cual of ['/inicio', pantalla, `/producto/${LECHE.id}`, '/resumen', '/ajustes']) {
        await ir(cual);
        nadaDelDueno();
      }
      expect(servidor.delDueno()).toEqual([]);
    },
    LARGA_MS,
  );
});

it('el dueño abre un producto por un enlace: el costo sale, y no queda buscando', async () => {
  await abrirComoDueno(servidor, { ruta: `/producto/${LECHE.id}` });
  await seLee('S/ 1234.57', 'te cuesta');
});

it.each([
  ['ver_resumen_dueno', '/resumen'],
  ['ver_producto_dueno', `/producto/${LECHE.id}`],
  ['ver_gastos', '/gastos'],
] as const)(
  'con el `rol` cambiado a mano, el 403 del servidor manda: %s en %s',
  async (operacion, pantalla) => {
    servidor.esVendedor = true;
    const app = await abrirComoDueno(servidor, { ruta: '/inicio', rol: 'dueno' });
    await ir(pantalla);
    await avanzar(61_000);
    expect(servidor.de(operacion).length).toBeGreaterThan(0);
    nadaDelDueno();
    expect(leido()).not.toMatch(/te cuesta S|ganancia S/);
    // No la saca de su sesión, y puede seguir vendiendo.
    expect(app.getPathname()).toBe(pantalla);
    expect(clavesCon(TOKEN)).toContain('sesion');
  },
);

it('el código que el dueño pidió llega con María ya adentro: no se le muestra, ni queda', async () => {
  const app = await agregando(servidor);
  await llenarVendedor({ nombre: 'Ana', celular: '900000005' });
  const soltar = servidor.retener('agregar_vendedor');
  await pulsar(T.crearCodigo);
  await ir('/ingreso');
  servidor.vendedores = LOS_VENDEDORES;
  await entraMaria();
  soltar({
    status: 201,
    cuerpo: {
      vendedor: { ...MARIA, nombre: 'Ana', celular: '900000005', estado: 'por_entrar', usado: null },
      codigo: CODIGO,
      vence: EL_28 + 24 * 60 * 60 * 1000,
    },
  });
  await avanzar(1000);
  expect(app.getPathname()).toBe('/inicio');
  expect(dondeQueda(app, CODIGO)).toEqual([]);
  expect(dondeQueda(app, PIN)).toEqual([]);
});

it('a María la quitan con ventas por enviar y entra el dueño: ninguna se pierde ni sale con otra cuenta', async () => {
  const cola = colaDe(3, GASEOSA, EL_28);
  cola.forEach(({ id }) => servidor.trabadas.add(id));
  escribirVentasDeLa006({ cola });
  almacen.set('sesion', JSON.stringify({ token: 'ab'.repeat(32), bodega: BODEGA, rol: 'vendedor' }));
  almacen.set('pases', JSON.stringify([[MARIA.celular, 'ab'.repeat(32), BODEGA.id]]));
  servidor.cerrarEste(MENSAJE_VENDEDOR.retirado, 'ab'.repeat(32));
  await arrancar(EL_28, '/inicio');
  await avanzar(61_000);
  await seLee(MENSAJE_VENDEDOR.retirado);
  await llenarIngreso('900000001', PIN);
  await tocar('Ingresar');
  await avanzar(1000);
  servidor.trabadas.clear();
  await avanzar(120_000);
  expect(servidor.ventas().map((v) => v.id).sort()).toEqual(cola.map(({ id }) => id).sort());
  expect(clavesCon(PIN)).toEqual([]);
});
