// Imprimir no cambia, repite ni demora una venta (spec 028, CA-13, CA-14, CA-17, CA-19 y CA-20). Con
// las ventas, el catálogo y la sesión de verdad, sin pantallas.
import {
  almacen,
  avanzar,
  expuestoEnAlgunLado,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { AJENA, correr } from '../productos/tests/catalogo';
import {
  CO_01_COMPLETO,
  confirmada,
  efectivo,
  enVentas,
  llevar,
  terminar,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import { imprimirEn } from './tests/impresora';
import {
  type App,
  type Bluetooth,
  crearBluetooth,
  DIRECCION,
  encenderConSesion,
  FALLAS,
  laVenta,
  mandadas,
  muchoDespues,
  seguir,
  TARDA,
  tocarImprimir,
  yaElegida,
} from './tests/tiquetera';
import { idDe } from './tests/papeles';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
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
  // CA-19: ya bajó los productos, y desde aquí no hay internet.
  servidor.cortado = true;
});
afterEach(async () => {
  servidor.cortado = false;
  await correr();
  // Si no llegó a encender, el motivo ya se dijo.
  (app as App | undefined)?.matar();
  expect(servidor.violaciones).toEqual([]);
  // Ni la venta ni la tiquetera quedan en los registros.
  for (const dato of ['BodegaRosita', 'Gaseosa', DIRECCION]) {
    expect(expuestoEnAlgunLado(dato)).toEqual([]);
  }
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Cobra CO-01 y manda su papel, como hará «Cobrar»: después de guardarla y sin esperar. */
async function cobrar() {
  await llevar(app.ventas, ...CO_01_COMPLETO);
  const id = await confirmada(app.ventas, efectivo(2000));
  expect(app.imprimir.imprimirAlCobrar(id, delCelular(id))).toBeUndefined();
  return id;
}
const porEnviar = () => app.ventas.verVentas().porEnviar;
const delCelular = (id: string) =>
  app.venta.deEsteCelular('Bodega Rosita', porEnviar().find((venta) => venta.id === id)!);
const estados = async () => (await app.impresiones()).map(({ estado }) => estado);

describe('CA-13 · con «siempre»', () => {
  it('sin internet, el papel de la venta sale una vez', async () => {
    const id = await cobrar();
    await muchoDespues();
    expect(bluetooth.envios).toHaveLength(1);
    const papel = imprimirEn(32, bluetooth.envios[0]!.bytes).map(({ texto }) => texto);
    expect(papel).toContain('TOTAL                   S/ 17.00');
    expect(papel).toContain('Vuelto                      3.00');
    await expect(app.impresiones()).resolves.toEqual([
      { id, total: 1700, estado: 'enviado', vista: false },
    ]);
  });

  it.each(['colgada', 'no_conecta'] as const)(
    'cinco ventas seguidas con la tiquetera «%s»: las cinco guardadas, sin demora',
    async (pasa) => {
      bluetooth.pasa = pasa;
      const antes = Date.now();
      const ids: string[] = [];
      // `confirmada` falla si la venta no se guarda enseguida.
      for (let i = 0; i < 5; i += 1) ids.push(await cobrar());
      expect(Date.now() - antes).toBeLessThan(1000);
      expect(porEnviar().map(({ id }) => id)).toEqual(ids);
      for (const id of ids) expect(enVentas()).toContain(id);
    },
  );
});

it.each(FALLAS)('CA-14 · «%s»: la venta, la cola, `ventas.db` y el stock quedan idénticos', async (falla) => {
  bluetooth.pasa = falla;
  const id = await cobrar();
  const foto = () =>
    structuredClone([app.ventas.verVentas(), app.catalogo.verCatalogo().productos, enVentas()]);
  const antes = foto();
  const pedidos = servidor.pedidos.length;
  await avanzar(TARDA + 100);
  await expect(estados()).resolves.toEqual([falla]);
  const otra = seguir(app.imprimir.imprimir(id, delCelular(id)));
  await avanzar(TARDA + 100);
  expect(otra.salio).toBe(falla);
  expect(foto()).toEqual(antes);
  // CA-19: imprimir no le habla al servidor.
  expect(servidor.pedidos).toHaveLength(pedidos);
});

it.each([
  ['al cobrar', 1],
  ['mientras conecta', TARDA / 2],
  ['mientras reposa', TARDA + 500],
  ['al terminar', 60_000],
])('CA-17 · si la app muere %s, la venta está y no se imprime nada solo', async (_, espera) => {
  const id = await cobrar();
  tocarImprimir(app, 2);
  await avanzar(espera);
  const mandados = bluetooth.envios.length;
  app.matar();
  app = await encenderConSesion(bluetooth);
  expect(porEnviar().map((venta) => venta.id)).toEqual([id]);
  await expect(app.impresiones()).resolves.toEqual([]);
  await muchoDespues();
  expect(bluetooth.envios).toHaveLength(mandados);
  await expect(app.impresiones()).resolves.toEqual([]);
});

it.each(['persona', 'servidor'] as const)(
  'CA-20 · al cerrar la sesión (la cierra: %s) mientras imprime y entrar con otra bodega',
  async (quien) => {
    [1, 2, 3].forEach((n) => tocarImprimir(app, n));
    await correr();
    await expect(terminar(app.sesion.olvidarSesion(TOKEN, quien))).resolves.toBe('borrada');
    await expect(app.impresiones()).resolves.toEqual([]);

    almacen.set('sesion', JSON.stringify(AJENA));
    void app.catalogo.abrirCatalogo(AJENA, app.ventas.abrirVentas(AJENA));
    const nueva = seguir(app.imprimir.imprimir(idDe(4), laVenta(4)));
    await muchoDespues();
    expect(nueva.salio).toBe('enviado');
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 4']);
    expect((await app.impresiones()).map(({ id }) => id)).toEqual([idDe(4)]);
  },
);

it('CA-20 · si la sesión que se cierra no es la de ahora, nada se descarta', async () => {
  [1, 2].forEach((n) => tocarImprimir(app, n));
  await expect(terminar(app.sesion.olvidarSesion(AJENA.token))).resolves.toBe('otra');
  await muchoDespues();
  expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2']);
  await expect(estados()).resolves.toEqual(['enviado', 'enviado']);
});
