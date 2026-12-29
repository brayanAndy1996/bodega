// Actualizar desde la app de la 010 (spec 011, CA-31). Lo que dejó en el celular se escribe aquí
// como lo dejaba ella: `catalogo.db` con sus clientes, y `ventas.db` con un fiado por enviar, uno no
// aceptado y «Última venta» fiada. Los archivos no cambian de forma.
import type { Cliente } from '@mi-bodega/cliente';
import { DatabaseSync } from 'node:sqlite';

import { MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import {
  correr,
  escribirCatalogoAnterior,
  rutaDelArchivo,
  SESION,
} from '../productos/tests/catalogo';
import { escribirConexion, HORA } from '../productos/tests/conexion';
import {
  escribirVentasDeLa006,
  filasDeCola,
  tablasDe,
  textosGuardados,
  ventaDeLa008,
} from '../ventas/tests/archivos';
import { AHORA, MINUTO } from '../ventas/tests/hechas';
import { encenderEntera, type Proceso, reencenderEntera } from '../ventas/tests/proceso';
import {
  CO_01_COMPLETO,
  fiadoA,
  irA,
  LECHE,
  rutaDeVentas,
  terminar,
  TIENDA_POR_KILO,
} from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, deudaVista, guardado, LUCIA } from './tests/clientes';
import { unPago } from './tests/pagos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const POR_ENVIAR = ventaDeLa008(1, 1700, CO_01_COMPLETO, {
  hora: AHORA - 5 * MINUTO,
  pago: fiadoA(CARMEN),
});
const NO_ACEPTADA = ventaDeLa008(2, 450, [[LECHE, 1]], {
  hora: AHORA - 9 * MINUTO,
  pago: fiadoA(LUCIA),
  rechazo: MENSAJE.clienteNoExiste,
});
const ULTIMA = { id: POR_ENVIAR.id, total: 1700, vuelto: 0, hora: POR_ENVIAR.hora, fiado: true };
const DIEZ = unPago(1, CARMEN, 1000);

/** Las dos tablas que sumó la 010, con esa lista ya bajada entera. */
function escribirClientesDeLa010(lista: readonly Cliente[]) {
  const base = new DatabaseSync(rutaDelArchivo());
  try {
    base.exec(`
      CREATE TABLE clientes (id TEXT PRIMARY KEY, version INTEGER NOT NULL, datos TEXT NOT NULL);
      CREATE TABLE estado_clientes (bodega TEXT PRIMARY KEY, desde INTEGER NOT NULL, completo INTEGER NOT NULL);
    `);
    const desde = Math.max(...lista.map((c) => c.version));
    base.prepare('INSERT INTO estado_clientes VALUES (?, ?, 1)').run(SESION.bodega.id, desde);
    const fila = base.prepare('INSERT INTO clientes VALUES (?, ?, ?)');
    for (const c of lista) fila.run(c.id, c.version, JSON.stringify(c));
  } finally {
    base.close();
  }
}
/** Los campos de cada cliente guardado, sin repetir. */
function camposGuardados(): string[] {
  const base = new DatabaseSync(rutaDelArchivo(), { readOnly: true });
  try {
    const filas = base.prepare('SELECT datos FROM clientes').all() as { datos: string }[];
    return [...new Set(filas.map((f) => Object.keys(JSON.parse(f.datos) as object).sort().join()))];
  } finally {
    base.close();
  }
}
const comoEstabanLosArchivos = () => {
  expect(tablasDe(rutaDelArchivo())).toEqual({
    estado: ['bodega', 'desde', 'completo'],
    productos: ['id', 'version', 'datos'],
    conexion: ['bodega', 'lista', 'contacto', 'visto'],
    clientes: ['id', 'version', 'datos'],
    estado_clientes: ['bodega', 'desde', 'completo'],
    // 022: la única nueva, que la app de la 010 no mira.
    solo_ver: ['bodega', 'solo_ver'],
  });
  expect(tablasDe(rutaDeVentas())).toEqual({
    actual: ['bodega', 'datos'],
    ultima: ['bodega', 'datos'],
    cola: ['id', 'bodega', 'datos', 'rechazo'],
  });
  expect(camposGuardados()).toEqual(['celular,deuda,edicion,id,nombre,ultima_vez,version']);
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
  escribirClientesDeLa010(CLIENTES);
  escribirVentasDeLa006({ ultima: ULTIMA, cola: [NO_ACEPTADA, POR_ENVIAR] });
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

it('CA-31 · sin internet sigue todo como estaba, y nadie lo reescribe', async () => {
  servidor.cortado = true;
  app = await encenderEntera();
  expect(app.catalogo.verCatalogo()).toMatchObject({ clientesCompletos: true, perdido: false });
  expect(guardado(app, CARMEN)).toEqual(CARMEN);
  expect(deudaVista(app, CARMEN)).toBe(2950);
  expect(app.ventas.verVentas()).toMatchObject({
    ultima: ULTIMA,
    porEnviar: [{ id: POR_ENVIAR.id, pago: fiadoA(CARMEN) }],
    noAceptadas: [{ id: NO_ACEPTADA.id, mensaje: MENSAJE.clienteNoExiste }],
    ilegible: false,
  });
  // El pago no sale, no se guarda y no toca nada.
  await expect(terminar(app.pagos.anotarPago(DIEZ))).resolves.toEqual({ estado: 'sin_conexion' });
  expect(deudaVista(app, CARMEN)).toBe(2950);
  expect(textosGuardados('ultima')).toEqual([JSON.stringify(ULTIMA)]);
  expect(filasDeCola()).toHaveLength(2);
  comoEstabanLosArchivos();
});

it('CA-31 · con internet se paga y se anula con lo que ya había, y los archivos no cambian de forma', async () => {
  app = await encenderEntera();
  // Los clientes no se bajaron otra vez desde el principio.
  expect(servidor.desdesDeClientes()[0]).toBe(1004);
  expect(servidor.cliente(CARMEN.id).deuda).toBe(2950);
  await expect(terminar(app.pagos.anotarPago(DIEZ))).resolves.toMatchObject({
    estado: 'anotado', cliente: { deuda: 1950 },
  });
  await expect(terminar(app.hechas.anular(POR_ENVIAR.id))).resolves.toMatchObject({
    estado: 'anulada', cliente: { deuda: 250 },
  });
  await correr();
  comoEstabanLosArchivos();
  // Lo que dejó esta app también lo lee la de la 010: son los mismos campos.
  servidor.cortado = true;
  app = await reencenderEntera(app);
  expect(deudaVista(app, CARMEN)).toBe(250);
  expect(app.ventas.verVentas()).toMatchObject({
    ultima: { id: POR_ENVIAR.id, anulada: true },
    noAceptadas: [{ id: NO_ACEPTADA.id }],
  });
});
