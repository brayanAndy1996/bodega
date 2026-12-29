// CA-23 (spec 013): a un celular cerrado, con internet y la app abierta en cualquier pantalla, le sale
// «Ingreso» en 60 segundos o menos con el mensaje del servidor; también si lo descubre «Salir». El
// mensaje es uno que solo el servidor simulado conoce. Qué se borra lo prueba `cierre-guardado.test.ts`.
import { screen } from 'expo-router/testing-library';

import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import { cerrarApp } from '../productos/tests/catalogo';
import { olvidarRecados } from '../productos/recados';
import { noDice } from '../ventas/tests/anular';
import { arrancar, cerrar, irACobrar, lineas, pulsar, seLee, vender } from '../ventas/tests/pantallas';
import { GASEOSA, irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  avisos,
  campo,
  demora,
  error,
  guardarSesion,
  llenarCambio,
  llenarIngreso,
  MENSAJE,
  olvidarElProceso,
  OTRO_TOKEN,
  prepararCelular,
  sesionGuardada,
  tocable,
  tocar,
} from './tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from './tests/celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta?: string) => {
  const app = await arrancar(Date.now(), ruta);
  await avanzar(500);
  return app;
};
/** «Ingreso» con ese aviso y ningún otro. */
async function enIngresoCon(mensaje: string) {
  await seLee(mensaje);
  // Desde la 021, lo que pasó va en lugar del saludo (docs/diseno 20d).
  expect(screen.getByRole('header', { name: 'Ingresar' })).toBeOnTheScreen();
  expect(avisos()).toEqual([mensaje]);
  await campo('Tu PIN');
  expect(almacen.has('sesion')).toBe(false);
}
async function volverAEntrar() {
  await llenarIngreso();
  await tocar('Ingresar');
  await avanzar(1000);
  await tocable('Ajustes');
}

const VENTA = '00000000-0000-4000-a000-000000000001';
const RUTAS = [
  '/inicio', '/productos', '/escanear', '/venta', '/por-enviar',
  '/ventas', `/ventas/${VENTA}`,
  '/fiados', `/cuenta/${CARMEN.id}`, `/pagar/${CARMEN.id}`, '/cliente/nuevo', `/cliente/${CARMEN.id}`,
  '/producto/nuevo', `/producto/${LECHE.id}`, `/editar/${LECHE.id}`, `/llegada/${LECHE.id}`,
  `/corregir/${LECHE.id}`,
  '/ajustes', '/cambiar-pin', '/celulares',
];

describe('CA-23 · en 60 segundos o menos', () => {
  it.each(RUTAS)('desde %s', async (ruta) => {
    const app = await abrir(ruta);
    expect(app.getPathname()).toBe(ruta);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });

  it('desde «Cobrar», con una venta a medias, que queda para cuando vuelva a entrar', async () => {
    const app = await abrir('/inicio');
    await vender([GASEOSA, 2]);
    await irACobrar();
    expect(app.getPathname()).toBe('/cobrar');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    await enIngresoCon(SOLO_DEL_SERVIDOR);
    await volverAEntrar();
    expect(lineas()).toEqual([[GASEOSA.nombre, 2]]);
  });

  it('desde «Tiquetera», abierta por Ajustes', async () => {
    const app = await abrir('/ajustes');
    await pulsar('Tiquetera');
    expect(app.getPathname()).toBe('/tiquetera');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });

  it.each([MENSAJE.otroCelular, MENSAJE.cerradoPorElDueno, MENSAJE.sesionCerrada])(
    'letra por letra: «%s»',
    async (mensaje) => {
      await abrir('/inicio');
      servidor.cerrarEste(mensaje);
      await avanzar(60_000);
      await enIngresoCon(mensaje);
    },
  );

  it('si estaba sin internet, al volver', async () => {
    const app = await abrir('/inicio');
    servidor.cortado = true;
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(120_000);
    // No se entera: sigue mostrando lo que tenía.
    expect(app.getPathname()).toBe('/inicio');
    noDice(SOLO_DEL_SERVIDOR);
    servidor.cortado = false;
    await avanzar(60_000);
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });
});

describe('CA-23 · si lo descubre otro', () => {
  it('«Salir»', async () => {
    const app = await abrir('/ajustes');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await pulsar('Salir');
    await avanzar(1000);
    expect(servidor.de('salir')).toHaveLength(1);
    expect(app.getPathname()).toBe('/ingreso');
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });

  it('«Cambiar mi PIN»', async () => {
    await abrir('/cambiar-pin');
    servidor.responder('cambiar_pin', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    await llenarCambio();
    await pulsar('Cambiar mi PIN');
    await avanzar(500);
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });
});

describe('CA-23 · el mensaje se dice una vez', () => {
  it('ir a «Crear mi bodega» y volver ya no lo muestra', async () => {
    await abrir('/inicio');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    await enIngresoCon(SOLO_DEL_SERVIDOR);
    await pulsar('Crear mi bodega');
    await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    noDice(SOLO_DEL_SERVIDOR);
  });

  it('un rechazo tardío no cambia lo que ve quien ya volvió a entrar; el cierre siguiente dice el suyo', async () => {
    const soltar = servidor.retener('listar_productos');
    const app = await abrir('/ajustes');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await pulsar('Salir');
    await avanzar(1000);
    await enIngresoCon(SOLO_DEL_SERVIDOR);
    await volverAEntrar();
    soltar(error(401, 'sesion_cerrada', 'Este mensaje inventado llegó tarde.'));
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    noDice('Este mensaje inventado llegó tarde.', SOLO_DEL_SERVIDOR);
    expect(sesionGuardada()).toMatchObject({ token: OTRO_TOKEN });

    const OTRO_MOTIVO = 'Otro motivo inventado 5512.';
    servidor.cerrarEste(OTRO_MOTIVO);
    await avanzar(60_000);
    await enIngresoCon(OTRO_MOTIVO);
  });
});

describe('CA-23 · la app muere en medio', () => {
  async function morir() {
    olvidarElProceso();
    demora.ms = 0;
    await cerrar();
    olvidarRecados();
  }

  it('antes de borrar la sesión: al abrirla sale «Ingreso» con el mensaje', async () => {
    await abrir('/inicio');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    demora.ms = 5000;
    await avanzar(32_000);
    await morir();
    expect(almacen.has('sesion')).toBe(true);
    await abrir();
    await avanzar(1000);
    await enIngresoCon(SOLO_DEL_SERVIDOR);
  });

  it('después de borrarla: la bienvenida, sin aviso', async () => {
    await abrir('/inicio');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await avanzar(31_000);
    await morir();
    await abrir();
    await tocable('Empezar');
    expect(avisos()).toEqual([]);
    await pulsar('Ya tengo cuenta');
    await campo('Tu PIN');
    noDice(SOLO_DEL_SERVIDOR);
  });
});
