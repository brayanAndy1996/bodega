// Los 3 días sin internet y el reloj (spec 007, CA-9 a CA-15; plan.md, «Valores exactos»; y con lo
// que se vende por kilo, spec 008, plan.md, «Con la 007»). La app
// entera menos las pantallas: ventas y catálogo en un proceso que puede morir. La regla sola está
// en `permiso.test.ts` y las horas que se guardan, en `productos/conexion.test.ts`.
import {
  avanzar,
  cambiarEstado,
  error,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { centimos } from '../calculo';
import { correr } from '../productos/tests/catalogo';
import { DIA, HORA, LUNES, MINUTO, SEGUNDO } from '../productos/tests/conexion';
import { colaDe, escribirVentasDeLa006 } from './tests/archivos';
import { encenderEntera, type Proceso, reencenderEntera } from './tests/proceso';
import {
  comoSeGuardan,
  confirmada,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llenar,
  llevar,
  PAN,
  PAPA,
  pesa,
  por,
  terminar,
  TIENDA,
  TRES_HORAS,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const PUEDE = { estado: 'puede', hasta: null };
const SIN_CONTACTO = { estado: 'sin_contacto' };
const RELOJ = { estado: 'reloj' };

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const permiso = () => ver().permiso;
const conexion = () => app.catalogo.verCatalogo().conexion!;
const pendientes = () => ver().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id);

/** «Probar de nuevo», o la bajada de cada 30 segundos. */
const probar = () => terminar(app.catalogo.actualizarCatalogo());

/** El celular pasa a esa hora con la app abierta, y la app prueba la conexión. */
async function aLas(hora: number) {
  irA(hora);
  await probar();
  irA(hora);
  app.ventas.revisarVenta();
}

/** Abre con internet el lunes, y enseguida se corta. Devuelve la hora de ese contacto. */
async function sinSenalDesdeElLunes(): Promise<number> {
  app = await encenderEntera();
  servidor.cortado = true;
  const { contacto } = conexion();
  expect(contacto - LUNES).toBeGreaterThanOrEqual(0);
  expect(contacto - LUNES).toBeLessThanOrEqual(50);
  return contacto;
}

/** No se empieza ninguna venta, y lo que hay por enviar no cambia. */
function bloqueada(motivo: object) {
  const antes = ver().porEnviar;
  expect(permiso()).toEqual(motivo);
  expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
  expect(app.ventas.guardarPesada('a', PAPA, pesa(677))).toBe('sin_permiso');
  expect(app.ventas.guardarPesada('b', PAPA, por(200))).toBe('sin_permiso');
  expect(app.ventas.guardarOtroMonto('c', centimos(200))).toBe('sin_permiso');
  expect(ver().lineas).toEqual([]);
  expect(ver().porEnviar).toEqual(antes);
}

/** Se empieza una venta, y se deja otra vez vacía. */
async function deja(hasta: number | null = null) {
  expect(permiso()).toEqual({ estado: 'puede', hasta });
  expect(app.ventas.agregar(LECHE)).toBe('listo');
  app.ventas.vaciar();
  // Por kilo y con «Otro monto», lo mismo.
  expect(app.ventas.guardarPesada('a', PAPA, por(200))).toBe('listo');
  app.ventas.vaciar();
  expect(app.ventas.guardarOtroMonto('b', centimos(200))).toBe('listo');
  app.ventas.vaciar();
  await correr();
}

describe('CA-9 · 3 días sin internet', () => {
  it('avisa a las 48 horas y no deja empezar a las 72', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 48 * HORA - SEGUNDO);
    await deja();
    await aLas(contacto + 48 * HORA);
    await deja(contacto + 72 * HORA);
    // La medianoche de Lima no cambia el límite: cambia cómo se dice.
    await aLas(Date.parse('2026-12-24T05:00:00Z'));
    await deja(contacto + 72 * HORA);
    await aLas(contacto + 72 * HORA - SEGUNDO);
    await deja(contacto + 72 * HORA);
    await aLas(contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
  });

  it('se cumple el plazo con la app a la vista y sin tocar nada', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - MINUTO);
    let avisos = 0;
    const dejar = app.ventas.suscribirVentas(() => (avisos += 1));
    await avanzar(95 * SEGUNDO);
    dejar();
    expect(permiso()).toEqual(SIN_CONTACTO);
    expect(avisos).toBeGreaterThan(0);
  });

  it('al agregar se mira la hora de ese momento, aunque nadie lo haya revisado', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - SEGUNDO);
    irA(contacto + 72 * HORA);
    expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
    expect(permiso()).toEqual(SIN_CONTACTO);
  });

  it('al volver a la app se revisa enseguida, sin esperar a la conexión', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 47 * HORA);
    await cambiarEstado('background');
    irA(contacto + 73 * HORA);
    servidor.retener('listar_productos');
    await cambiarEstado('active');
    expect(permiso()).toEqual(SIN_CONTACTO);
  });

  it('mientras el permiso no cambia, revisar no avisa ni cambia la referencia', async () => {
    const contacto = await sinSenalDesdeElLunes();
    for (const horas of [1, 50, 80]) {
      await aLas(contacto + horas * HORA);
      let avisos = 0;
      const dejar = app.ventas.suscribirVentas(() => (avisos += 1));
      const antes = ver();
      app.ventas.revisarVenta();
      app.ventas.revisarVenta();
      expect(ver()).toBe(antes);
      expect(avisos).toBe(0);
      dejar();
    }
  });
});

describe('CA-10 · se bloquea empezar, no terminar', () => {
  it('con una a medias se agrega, se cambia, se cobra y se confirma; la siguiente no empieza', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - MINUTO);
    await llenar(app.ventas, [LECHE, 1]);
    await aLas(contacto + 72 * HORA + MINUTO);
    expect(permiso()).toEqual(SIN_CONTACTO);

    await llenar(app.ventas, [GASEOSA, 1], [LECHE, 1]);
    expect(app.ventas.cambiarCantidad(GASEOSA.id, 3)).toBe('listo');
    expect(app.ventas.usarPrecio({ ...LECHE, precio: 500 })).toBe('listo');
    expect(ver().lineas).toEqual([linea(LECHE, 2, 500), linea(GASEOSA, 3)]);
    const id = await confirmada(app.ventas, YAPE);
    expect(ver()).toMatchObject({ lineas: [], ultima: { total: 1900 }, porEnviar: [{ id }] });
    bloqueada(SIN_CONTACTO);
  });

  it('008 · con una a medias también entra lo que va por kilo y «Otro monto»', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - MINUTO);
    await llevar(app.ventas, ['a', PAPA, pesa(677)]);
    await aLas(contacto + 72 * HORA + MINUTO);
    expect(permiso()).toEqual(SIN_CONTACTO);
    await llevar(app.ventas, ['b', PAPA, por(200)], ['c', 305], ['a', PAPA, pesa(150)]);
    expect(ver().lineas).toEqual(
      comoSeGuardan(['a', PAPA, pesa(150)], ['b', PAPA, por(200)], ['c', 305]),
    );
    const id = await confirmada(app.ventas, YAPE);
    // 0.53 + 2.00 + 3.05.
    expect(ver()).toMatchObject({ lineas: [], ultima: { total: 558 }, porEnviar: [{ id }] });
    bloqueada(SIN_CONTACTO);
  });

  it('008 · al quitar la única pesada, ya no se empieza otra', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - MINUTO);
    await llevar(app.ventas, ['a', PAPA, pesa(677)]);
    await aLas(contacto + 72 * HORA);
    app.ventas.quitarLinea('a');
    await correr();
    bloqueada(SIN_CONTACTO);
  });

  it('008 · se cumplen con la hoja abierta y nadie lo revisó: tampoco empieza', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - SEGUNDO);
    irA(contacto + 72 * HORA);
    expect(app.ventas.guardarPesada('a', PAPA, por(200))).toBe('sin_permiso');
    expect(permiso()).toEqual(SIN_CONTACTO);
  });

  it('también por el reloj, y tras cerrar la app con la venta a medias', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + 5 * HORA);
    await llenar(app.ventas, [LECHE, 1]);
    app = await reencenderEntera(app, LUNES + 4 * HORA);
    expect(permiso()).toEqual(RELOJ);
    await llenar(app.ventas, [LECHE, 1]);
    const id = await confirmada(app.ventas, YAPE);
    expect(pendientes()).toEqual([id]);
    bloqueada(RELOJ);
  });

  it('si la venta a medias se vacía, ya no se empieza otra', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 72 * HORA - MINUTO);
    await llenar(app.ventas, [LECHE, 1]);
    await aLas(contacto + 72 * HORA);
    expect(app.ventas.cambiarCantidad(LECHE.id, 0)).toBe('listo');
    await correr();
    bloqueada(SIN_CONTACTO);
  });

  it('con una de hace rato, primero se pregunta; «Seguir» deja terminarla', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 71 * HORA);
    await llenar(app.ventas, [LECHE, 1]);
    await aLas(contacto + 71 * HORA + TRES_HORAS + SEGUNDO);
    expect(permiso()).toEqual(SIN_CONTACTO);
    expect(ver().olvidada).not.toBeNull();
    expect(app.ventas.agregar(PAN)).toBe('olvidada');
    app.ventas.seguirConLaVenta();
    expect(app.ventas.agregar(PAN)).toBe('listo');
    await confirmada(app.ventas, YAPE);
    bloqueada(SIN_CONTACTO);
  });

  it('los productos y lo pendiente se siguen viendo', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await llenar(app.ventas, [LECHE, 1]);
    const id = await confirmada(app.ventas, YAPE);
    await aLas(contacto + 80 * HORA);
    expect(permiso()).toEqual(SIN_CONTACTO);
    expect(app.catalogo.verCatalogo().productos).toHaveLength(TIENDA.length);
    expect(pendientes()).toEqual([id]);
    expect(await terminar(app.ventas.enviarPendientes())).not.toBe('esperando');
  });
});

describe('CA-11 · solo se bloquea después de probar y fallar', () => {
  /** Cada permiso por el que pasa la app desde que se enciende. */
  async function encenderMirando(): Promise<object[]> {
    const vistos: object[] = [];
    app = await encenderEntera(undefined, ({ ventas, catalogo }) => {
      const anotar = () => vistos.push(ventas.verVentas().permiso);
      anotar();
      ventas.suscribirVentas(anotar);
      catalogo.suscribirCatalogo(anotar);
    });
    return vistos;
  }

  it('con internet, abrir tras 10 días no lo muestra en ningún momento', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + HORA);
    await correr();
    app.matar();
    servidor.cortado = false;
    irA(LUNES + 10 * DIA);
    const vistos = await encenderMirando();
    await deja();
    expect(vistos.length).toBeGreaterThan(3);
    for (const visto of vistos) expect(visto).toEqual(PUEDE);
  });

  it('sin internet, tampoco mientras prueba: recién al fallar', async () => {
    await sinSenalDesdeElLunes();
    await correr();
    app.matar();
    servidor.cortado = false;
    const soltar = servidor.retener('listar_productos');
    irA(LUNES + 10 * DIA);
    const vistos = await encenderMirando();
    await avanzar(5000);
    for (const visto of vistos) expect(visto).toEqual(PUEDE);
    await deja();
    soltar('sin_conexion');
    await correr();
    bloqueada(SIN_CONTACTO);
  });

  it('una vez bloqueada, probar de nuevo no la suelta hasta que contesten', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 80 * HORA);
    servidor.cortado = false;
    const soltar = servidor.retener('listar_productos');
    void app.catalogo.actualizarCatalogo();
    await avanzar(3000);
    bloqueada(SIN_CONTACTO);
    soltar('sin_conexion');
    await correr();
    bloqueada(SIN_CONTACTO);
  });

  it('si no se sabe cuándo fue el último contacto, se cuenta desde ahora', async () => {
    servidor.cortado = true;
    app = await encenderEntera();
    const desde = conexion().contacto;
    expect(desde - LUNES).toBeGreaterThanOrEqual(0);
    expect(desde - LUNES).toBeLessThanOrEqual(50);
    await deja();
    await aLas(desde + 72 * HORA - SEGUNDO);
    await deja(desde + 72 * HORA);
    await aLas(desde + 72 * HORA);
    bloqueada(SIN_CONTACTO);
  });
});

describe('CA-12 · qué es contacto', () => {
  it('un servidor que da 503 por 4 días nunca bloquea, y los 3 días empiezan después', async () => {
    app = await encenderEntera();
    for (let hora = 6; hora <= 96; hora += 6) {
      servidor.responder('listar_productos', NO_DISPONIBLE);
      await aLas(LUNES + hora * HORA);
      await deja();
    }
    servidor.cortado = true;
    const { contacto } = conexion();
    expect(contacto).toBe(LUNES + 96 * HORA);
    await aLas(contacto + 47 * HORA);
    await deja();
    app = await reencenderEntera(app, contacto + 71 * HORA);
    await deja(contacto + 72 * HORA);
    await aLas(contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
  });

  it('bloqueada, un 503 la suelta', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 80 * HORA);
    bloqueada(SIN_CONTACTO);
    servidor.cortado = false;
    servidor.responder('listar_productos', NO_DISPONIBLE);
    await probar();
    await deja();
  });

  it.each<[string, Respuesta]>([
    ['un wifi que contesta su página a todo', { status: 200, texto: '<html>Ingresa</html>' }],
    ['pedidos sin respuesta', 'sin_conexion'],
  ])('%s no es contacto', async (_, respuesta) => {
    app = await encenderEntera();
    const { contacto } = conexion();
    for (let hora = 8; hora < 72; hora += 8) {
      servidor.responder('listar_productos', respuesta);
      await aLas(contacto + hora * HORA);
      await deja(hora >= 48 ? contacto + 72 * HORA : null);
    }
    servidor.responder('listar_productos', respuesta);
    await aLas(contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
  });

  it('abrir la app tampoco', async () => {
    const contacto = await sinSenalDesdeElLunes();
    for (const horas of [20, 40, 60]) {
      app = await reencenderEntera(app, contacto + horas * HORA);
      await deja(horas >= 48 ? contacto + 72 * HORA : null);
    }
    app = await reencenderEntera(app, contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
  });
});

describe('CA-13 · cómo se sale', () => {
  it('sola, en 30 segundos o menos', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 80 * HORA);
    bloqueada(SIN_CONTACTO);
    servidor.cortado = false;
    await avanzar(30 * SEGUNDO);
    await deja();
    expect(conexion().contacto).toBeGreaterThan(contacto + 80 * HORA);
  });

  it('con «Probar de nuevo»', async () => {
    const contacto = await sinSenalDesdeElLunes();
    await aLas(contacto + 80 * HORA);
    await probar();
    bloqueada(SIN_CONTACTO);
    servidor.cortado = false;
    await probar();
    await deja();
  });

  it('con 500 ventas en cola, con la primera respuesta y no al terminar de enviarlas', async () => {
    app = await encenderEntera();
    await correr();
    app.matar();
    escribirVentasEnCola(500);
    servidor.cortado = true;
    irA(LUNES + 4 * DIA);
    app = await encenderEntera();
    bloqueada(SIN_CONTACTO);
    expect(pendientes()).toHaveLength(500);

    servidor.cortado = false;
    servidor.otroCelular({ id: PAN.id, precio: 40 });
    const soltar = servidor.retener('vender');
    void app.catalogo.actualizarCatalogo();
    await correr();
    expect(app.catalogo.verCatalogo().fallo).toBeNull();
    expect(pendientes()).toHaveLength(500);
    expect(guardadas()).toEqual([]);
    await deja();
    // Lo bajado sí espera a las ventas, como en la 006.
    const precio = () =>
      app.catalogo.verCatalogo().productos.find((p) => p.id === PAN.id)?.precio;
    expect(precio()).toBe(30);
    // La primera no llega y el recorrido termina: ya no hay que esperarlas.
    soltar(NO_DISPONIBLE);
    servidor.responder('vender', NO_DISPONIBLE);
    await correr();
    expect(precio()).toBe(40);
  });

  it('si la app muere mientras las envía, ese contacto vale', async () => {
    const contacto = await sinSenalDesdeElLunes();
    for (let i = 0; i < 3; i += 1) {
      await llenar(app.ventas, [LECHE, 1]);
      await confirmada(app.ventas, YAPE);
    }
    await aLas(contacto + 80 * HORA);
    bloqueada(SIN_CONTACTO);
    servidor.cortado = false;
    servidor.retener('vender');
    void app.catalogo.actualizarCatalogo();
    await correr();
    expect(conexion().contacto).toBeGreaterThanOrEqual(contacto + 80 * HORA);
    expect(pendientes()).toHaveLength(3);

    app.matar();
    servidor.cortado = true;
    irA(contacto + 127 * HORA);
    app = await encenderEntera();
    expect(pendientes()).toHaveLength(3);
    await deja();
  });

  function escribirVentasEnCola(cuantas: number) {
    escribirVentasDeLa006({ cola: colaDe(cuantas, GASEOSA) });
  }
});

describe('CA-14 · el reloj hacia atrás', () => {
  it('10:00 no hacen nada y 10:01 bloquean', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + 5 * HORA);
    const { visto } = conexion();
    irA(visto - 10 * MINUTO);
    app.ventas.revisarVenta();
    await deja();
    irA(visto - 10 * MINUTO - SEGUNDO);
    app.ventas.revisarVenta();
    bloqueada(RELOJ);
    // Seguir probando sin internet no lo perdona.
    await avanzar(65 * SEGUNDO);
    irA(visto - 10 * MINUTO - SEGUNDO);
    app.ventas.revisarVenta();
    bloqueada(RELOJ);
  });

  it('también si se cambió con la app cerrada', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + 5 * HORA);
    const { visto } = conexion();
    app = await reencenderEntera(app, visto - 10 * MINUTO - SEGUNDO);
    bloqueada(RELOJ);
    app = await reencenderEntera(app, visto - 2 * DIA);
    bloqueada(RELOJ);
    app = await reencenderEntera(app, visto - 5 * MINUTO);
    await deja();
  });

  it('poner bien la hora desbloquea sin internet, al volver a la app', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + 5 * HORA);
    await aLas(LUNES + 3 * HORA);
    bloqueada(RELOJ);
    await cambiarEstado('background');
    irA(LUNES + 5 * HORA + MINUTO);
    servidor.retener('listar_productos');
    await cambiarEstado('active');
    await deja();
  });

  it('con internet no se ve nunca', async () => {
    app = await encenderEntera();
    const vistos: object[] = [];
    app.ventas.suscribirVentas(() => vistos.push(permiso()));
    for (const hora of [LUNES + 5 * HORA, LUNES, LUNES - 3 * DIA]) {
      await aLas(hora);
      await deja();
    }
    app = await reencenderEntera(app, LUNES - 5 * DIA);
    await deja();
    for (const visto of vistos) expect(visto).toEqual(PUEDE);
    // Y al cortarse, se cuenta desde la hora que hay.
    servidor.cortado = true;
    await probar();
    await deja();
  });

  it('un reloj que se adelantó y volvió, sin internet, pide conectarse', async () => {
    await sinSenalDesdeElLunes();
    await aLas(LUNES + DIA);
    await aLas(LUNES + HORA);
    bloqueada(RELOJ);
    servidor.cortado = false;
    await probar();
    await deja();
  });
});

describe('CA-15 · atrasar la hora 2 días y seguir sin internet', () => {
  /** Vende tres y atrasa la hora 2 días. Devuelve los identificadores y la hora de cada una. */
  async function venderYAtrasar(ahora: number) {
    await aLas(ahora);
    const ids: string[] = [];
    const horas: number[] = [];
    for (let i = 0; i < 3; i += 1) {
      await llenar(app.ventas, [LECHE, 1]);
      ids.push(await confirmada(app.ventas, YAPE));
      horas.push(ver().porEnviar.at(-1)!.hora);
      await avanzar(MINUTO);
    }
    await aLas(ahora - 2 * DIA);
    bloqueada(RELOJ);
    expect(pendientes()).toEqual(ids);
    return { ids, horas };
  }

  it('vendió 2 días después del contacto: sigue bloqueada al cumplirse los 3 días', async () => {
    const contacto = await sinSenalDesdeElLunes();
    const { ids, horas } = await venderYAtrasar(contacto + 47 * HORA);
    // 25 horas más de verdad: van 72, aunque el celular diga 24.
    for (const horasMas of [1, 12, 25]) {
      app = await reencenderEntera(app, contacto - HORA + horasMas * HORA);
      bloqueada(RELOJ);
    }
    // Con la hora bien puesta, lo que falta es conectarse.
    await aLas(contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
    expect(pendientes()).toEqual(ids);

    servidor.cortado = false;
    await avanzar(31 * SEGUNDO);
    expect([...guardadas()].sort()).toEqual([...ids].sort());
    expect(servidor.ventas().map((v) => v.datos.hora).sort()).toEqual(horas);
    expect(servidor.producto(LECHE.id).stock).toBe(21);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
    await deja();
  });

  it('vendió el mismo día del contacto: enseguida, y cuando el celular dice 3 días', async () => {
    const contacto = await sinSenalDesdeElLunes();
    const { ids } = await venderYAtrasar(contacto + HORA);
    await aLas(contacto + 72 * HORA);
    bloqueada(SIN_CONTACTO);
    servidor.cortado = false;
    await probar();
    await probar();
    expect([...guardadas()].sort()).toEqual([...ids].sort());
    await deja();
  });
});
