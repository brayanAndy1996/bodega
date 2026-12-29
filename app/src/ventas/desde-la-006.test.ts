// Actualizar desde la app de la 006 (spec 007, CA-23). Los dos archivos se escriben aquí como los
// dejaba aquella app, y se abren con la de ahora. Sin pantallas.
import { almacenado, error, MENSAJE, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import {
  correr,
  delDuenoEnElCelular,
  enElArchivo,
  escribirCatalogoAnterior,
  rutaDelArchivo,
  SESION,
} from '../productos/tests/catalogo';
import { conexionGuardada, HORA, LUNES } from '../productos/tests/conexion';
import { recibido } from '../tests/expo-sqlite';
import { alLeer, escribirVentasDeLa006, filasDeCola, tablasDe, ventaGuardada } from './tests/archivos';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import {
  confirmada,
  efectivo,
  enVentas,
  GASEOSA,
  irA,
  LECHE,
  linea,
  lineaDeLa006,
  llenar,
  PAN,
  rutaDeVentas,
  terminar,
  TIENDA,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const MINUTO = 60_000;
const A_MEDIAS = ventaGuardada(1, 0, []).id;
const MALA = ventaGuardada(2, 1200, [[LECHE, 2], [GASEOSA, 1]], {
  hora: LUNES - 9 * MINUTO,
  rechazo: MENSAJE.ventaInvalida,
});
const PRIMERA = ventaGuardada(3, 1500, [[LECHE, 1], [GASEOSA, 3], [PAN, 5]], {
  hora: LUNES - 8 * MINUTO,
  pago: efectivo(2000),
});
const SEGUNDA = ventaGuardada(4, 300, [[GASEOSA, 1]], { hora: LUNES - 7 * MINUTO });
const ULTIMA = { total: 300, vuelto: 0, hora: SEGUNDA.hora };

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  escribirCatalogoAnterior(TIENDA);
  escribirVentasDeLa006({
    actual: {
      id: A_MEDIAS,
      lineas: [lineaDeLa006(LECHE, 2), lineaDeLa006(PAN, 4)],
      cambio: LUNES - 5 * MINUTO,
    },
    ultima: ULTIMA,
    cola: [MALA, PRIMERA, SEGUNDA],
  });
  servidor.cortado = true;
  app = await encenderEntera();
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();

it('CA-23 · siguen la venta a medias, la cola, las no aceptadas y la lista', () => {
  expect(ver()).toMatchObject({
    lineas: [linea(LECHE, 2), linea(PAN, 4)],
    ultima: ULTIMA,
    olvidada: null,
    porEnviar: [
      {
        id: PRIMERA.id,
        lineas: alLeer(PRIMERA.lineas),
        pago: { medio: 'efectivo', paga_con: 2000 },
        total: 1500,
        hora: PRIMERA.hora,
        trabada: false,
      },
      {
        id: SEGUNDA.id,
        lineas: alLeer(SEGUNDA.lineas),
        pago: { medio: 'yape_plin' },
        total: 300,
        hora: SEGUNDA.hora,
        trabada: false,
      },
    ],
    noAceptadas: [
      {
        id: MALA.id,
        lineas: alLeer(MALA.lineas),
        pago: { medio: 'yape_plin' },
        total: 1200,
        hora: MALA.hora,
        mensaje: MENSAJE.ventaInvalida,
        anotada: false,
      },
    ],
    ilegible: false,
    permiso: { estado: 'puede', hasta: null },
  });
  expect(app.catalogo.verCatalogo()).toMatchObject({ completo: true, perdido: false });
  expect(app.catalogo.verCatalogo().productos).toHaveLength(TIENDA.length);
});

it('CA-23 · los 3 días cuentan desde que se abre', async () => {
  const { contacto } = app.catalogo.verCatalogo().conexion!;
  expect(contacto - LUNES).toBeGreaterThanOrEqual(0);
  expect(contacto - LUNES).toBeLessThanOrEqual(50);
  app.ventas.vaciar();
  app = await reencenderEntera(app, contacto + 72 * HORA - 1000);
  expect(ver().permiso).toEqual({ estado: 'puede', hasta: contacto + 72 * HORA });
  app = await reencenderEntera(app, contacto + 72 * HORA);
  expect(ver().permiso).toEqual({ estado: 'sin_contacto' });
});

it('CA-23 · la venta a medias se cobra con su identificador, y todo llega una vez', async () => {
  expect(await confirmada(app.ventas, YAPE)).toBe(A_MEDIAS);
  servidor.cortado = false;
  await terminar(app.catalogo.actualizarCatalogo());
  expect(servidor.ventas().map((v) => [v.id, v.total]).sort()).toEqual([
    [A_MEDIAS, 1020],
    [PRIMERA.id, 1500],
    [SEGUNDA.id, 300],
  ]);
  expect(await terminar(app.ventas.probarOtraVez(MALA.id))).toBe('listo');
  expect(servidor.ventas()).toHaveLength(4);
  expect(filasDeCola()).toEqual([]);
});

it('CA-23 · lo nuevo que se guarda son horas y si ya se anotó: ni costos ni el token', async () => {
  // Se usa todo lo nuevo, con y sin internet.
  expect(await terminar(app.ventas.yaLaAnote(MALA.id))).toBe('listo');
  servidor.cortado = false;
  servidor.responder('listar_productos', error(503, 'no_disponible', MENSAJE.noDisponible));
  await terminar(app.catalogo.actualizarCatalogo());
  await terminar(app.catalogo.actualizarCatalogo());
  servidor.cortado = true;
  await llenar(app.ventas, [GASEOSA, 1]);
  await confirmada(app.ventas, YAPE);
  await terminar(app.catalogo.actualizarCatalogo());

  // Las dos de clientes son de la 010: las mira `productos/clientes-guardados.test.ts`.
  const tablas = Object.entries(tablasDe(rutaDelArchivo()));
  expect(tablas.filter(([tabla]) => !tabla.includes('clientes'))).toEqual([
    ['estado', ['bodega', 'desde', 'completo']],
    ['productos', ['id', 'version', 'datos']],
    ['conexion', ['bodega', 'lista', 'contacto', 'visto']],
    // 022, «En el celular».
    ['solo_ver', ['bodega', 'solo_ver']],
  ]);
  expect(tablasDe(rutaDeVentas())).toEqual({
    actual: ['bodega', 'datos'],
    ultima: ['bodega', 'datos'],
    cola: ['id', 'bodega', 'datos', 'rechazo'],
  });
  expect(conexionGuardada()).toEqual([
    {
      bodega: SESION.bodega.id,
      lista: expect.any(Number) as number,
      contacto: expect.any(Number) as number,
      visto: expect.any(Number) as number,
    },
  ]);
  for (const { datos } of filasDeCola()) {
    const nuevos = Object.keys(datos).filter(
      (campo) => !['lineas', 'pago', 'total', 'hora'].includes(campo),
    );
    expect(nuevos).toEqual(datos.anotada ? ['anotada'] : []);
  }
  const guardado = [enElArchivo(), enVentas(), ...recibido, ...almacenado].join('\n');
  expect(guardado).not.toContain(TOKEN);
  expect(delDuenoEnElCelular()).toEqual([]);
});
