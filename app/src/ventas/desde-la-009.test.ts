// Actualizar desde la app de la 009 (spec 010, CA-33). Lo que dejó en el celular se escribe aquí
// como lo dejaba ella: `catalogo.db` sin clientes, y `ventas.db` con una venta a medias, una por
// enviar, una no aceptada y «Última venta» con su `id`.
import { avanzar, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES, deudaVista, guardado } from '../clientes/tests/clientes';
import { correr, enElArchivo, escribirCatalogoAnterior } from '../productos/tests/catalogo';
import { escribirConexion, HORA } from '../productos/tests/conexion';
import {
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  tablasDe,
  textosGuardados,
  ventaDeLa008,
} from './tests/archivos';
import { AHORA, MINUTO } from './tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import {
  CINCO_LECHES,
  CO_01_COMPLETO,
  comoSeGuardan,
  confirmada,
  efectivo,
  fiadoA,
  GASEOSA,
  irA,
  rutaDeVentas,
  TIENDA_POR_KILO,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const POR_ENVIAR = ventaDeLa008(1, 1700, CO_01_COMPLETO, {
  hora: AHORA - 5 * MINUTO,
  pago: efectivo(2000),
});
const NO_ACEPTADA = ventaDeLa008(2, 300, [[GASEOSA, 1]], {
  hora: AHORA - 9 * MINUTO,
  rechazo: MENSAJE.productoNoExiste,
});
const ULTIMA = { id: POR_ENVIAR.id, total: 1700, vuelto: 300, hora: POR_ENVIAR.hora };
const A_MEDIAS = {
  id: idDeVenta(3),
  lineas: comoSeGuardan(...CINCO_LECHES),
  cambio: AHORA - MINUTO,
};

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
  escribirCatalogoAnterior(TIENDA_POR_KILO);
  escribirConexion({ contacto: AHORA - HORA });
  escribirVentasDeLa006({ actual: A_MEDIAS, ultima: ULTIMA, cola: [NO_ACEPTADA, POR_ENVIAR] });
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});
const ver = () => app.ventas.verVentas();

it('CA-33 · sin internet sigue todo como estaba, y nadie lo reescribe', async () => {
  servidor.cortado = true;
  app = await encenderEntera();
  expect(app.catalogo.verCatalogo()).toMatchObject({
    completo: true, perdido: false, clientes: [], clientesCompletos: false,
    productos: { length: TIENDA_POR_KILO.length },
  });
  expect(ver()).toMatchObject({
    lineas: A_MEDIAS.lineas,
    ultima: ULTIMA,
    porEnviar: [{ id: POR_ENVIAR.id, lineas: POR_ENVIAR.lineas, pago: efectivo(2000) }],
    noAceptadas: [{ id: NO_ACEPTADA.id, mensaje: MENSAJE.productoNoExiste }],
    ilegible: false,
  });
  expect(ver().ultima).not.toHaveProperty('fiado');
  expect(textosGuardados('ultima')).toEqual([JSON.stringify(ULTIMA)]);
  expect(filasDeCola()).toHaveLength(2);
});

it('CA-33 · con internet los clientes bajan solos, y la venta a medias se puede fiar', async () => {
  app = await encenderEntera();
  expect(app.catalogo.verCatalogo()).toMatchObject({ clientesCompletos: true });
  expect(guardado(app, CARMEN)).toEqual(CARMEN);
  // Los productos no se bajaron otra vez.
  expect(servidor.desdes()[0]).toBe(Math.max(...TIENDA_POR_KILO.map((p) => p.version)));
  expect(servidor.ventas()).toMatchObject([{ id: POR_ENVIAR.id, total: 1700, marcas: [] }]);

  const id = await confirmada(app.ventas, fiadoA(CARMEN));
  expect(id).toBe(A_MEDIAS.id);
  expect(servidor.cliente(CARMEN.id).deuda).toBe(3500);
  expect(deudaVista(app, CARMEN)).toBe(3500);
  // `ventas.db` no cambió de forma: solo suma un medio.
  expect(tablasDe(rutaDeVentas())).toEqual({
    actual: ['bodega', 'datos'],
    ultima: ['bodega', 'datos'],
    cola: ['id', 'bodega', 'datos', 'rechazo'],
  });
  servidor.cortado = true;
  app = await reencenderEntera(app);
  await avanzar(1000);
  expect(guardado(app, CARMEN)).toMatchObject({ deuda: 3500 });
  expect(ver().noAceptadas).toMatchObject([{ id: NO_ACEPTADA.id }]);
  expect(enElArchivo()).toContain('Sra. Carmen');
});
