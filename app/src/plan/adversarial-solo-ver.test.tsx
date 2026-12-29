// Ataques a «Solo ver» en el celular (spec 022, A1): empezar una venta sin plan, perder o repetir una que
// ocurrió, y dejar bloqueado a quien ya activó. No repite lo de `solo-ver.test.ts` ni `en-la-cola.test.tsx`.
import { almacen, avanzar, error, MENSAJE, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { centimos } from '../calculo';
import { AJENA, correr, SESION } from '../productos/tests/catalogo';
import { HORA, LUNES } from '../productos/tests/conexion';
import { falla } from '../tests/expo-sqlite';
import { colaDe, escribirVentasDeLa006, filasDeCola } from '../ventas/tests/archivos';
import {
  encenderCerrada,
  encenderEntera,
  type Proceso,
  reencenderEntera,
} from '../ventas/tests/proceso';
import {
  confirmada,
  GASEOSA,
  irA,
  LECHE,
  llenar,
  PAPA,
  por,
  terminar,
  TIENDA,
  YAPE,
} from '../ventas/tests/ventas';
import { estaEnSoloVer } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(async () => {
  falla.sinEspacio = false;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const soloVer = () => estaEnSoloVer(app.catalogo.verCatalogo());
const guardadas = () => servidor.ventas().map((v) => v.id);
const enCola = () => filasDeCola().map((f) => f.id);

/** Cada venta que sale pasa antes por aquí, con su identificador y su token. */
function alVender(hacer: (id: string, suToken: string) => Promise<Response | null>) {
  const simulado = globalThis.fetch;
  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const pedido = new Request(entrada, opciones);
    const [, id] = /\/v1\/ventas\/([^/?]+)$/.exec(pedido.url) ?? [];
    if (id && pedido.method === 'PUT') {
      const suToken = pedido.headers.get('authorization')?.replace('Bearer ', '') ?? '';
      const suya = await hacer(id, suToken);
      if (suya) return suya;
    }
    return simulado(pedido);
  });
}

const esperar = (ms: number) => new Promise<void>((listo) => setTimeout(listo, ms));

function tope(): Response {
  const { status, cuerpo } = error(429, 'ventas_en_espera', MENSAJE.ventasEnEspera) as {
    status: number;
    cuerpo: unknown;
  };
  return new Response(JSON.stringify(cuerpo), {
    status,
    headers: { 'content-type': 'application/json' },
  });
}

describe('a quien ya activó', () => {
  // valores.md, «La app en «Solo ver»»: «vuelve todo solo: con la app a la vista, en 30 segundos o menos».
  it('la app vuelve en 30 segundos aunque todavía esté enviando lo que vendió sin señal', async () => {
    // Cincuenta ventas por enviar, y una señal en que cada una demora 2 segundos.
    escribirVentasDeLa006({ cola: colaDe(50, GASEOSA, LUNES) });
    alVender(async () => {
      await esperar(2000);
      return null;
    });
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    await avanzar(5000);
    expect(soloVer()).toBe(true);
    servidor.activan(AL_DIA);
    await avanzar(31_000);
    // Sigue enviando: si no, la prueba no dice nada.
    expect(app.ventas.verVentas().porEnviar.length).toBeGreaterThan(20);
    expect(soloVer()).toBe(false);
  });

  it('«Probar de nuevo» pregunta en el momento, sin esperar a que salga la cola ni enviar dos veces', async () => {
    escribirVentasDeLa006({ cola: colaDe(50, GASEOSA, LUNES) });
    alVender(async () => {
      await esperar(2000);
      return null;
    });
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    await avanzar(5000);
    expect(soloVer()).toBe(true);
    servidor.activan(AL_DIA);
    expect(await terminar(app.catalogo.probarSiSeActivo())).toBeUndefined();
    expect(app.ventas.verVentas().porEnviar.length).toBeGreaterThan(40);
    expect(soloVer()).toBe(false);
    await avanzar(130_000);
    expect(enCola()).toEqual([]);
    expect(servidor.enviadas()).toHaveLength(50);
    expect(new Set(guardadas()).size).toBe(50);
  });

  it('si el celular estaba lleno al activar, lo guarda después: abrirla sin internet no la bloquea', async () => {
    servidor.vence(VENCIDA);
    app = await encenderEntera();
    falla.sinEspacio = true;
    servidor.activan(AL_DIA);
    await avanzar(31_000);
    expect(soloVer()).toBe(false);
    falla.sinEspacio = false;
    await avanzar(31_000);
    servidor.cortado = true;
    app = await reencenderEntera(app);
    expect(soloVer()).toBe(false);
    expect(app.ventas.agregar(LECHE)).toBe('listo');
  });
});

it('si vence durante un envío largo, la app se entera en 30 segundos o menos', async () => {
  escribirVentasDeLa006({ cola: colaDe(50, GASEOSA, LUNES) });
  alVender(async () => {
    await esperar(2000);
    return null;
  });
  app = await encenderEntera();
  await avanzar(5000);
  expect(soloVer()).toBe(false);
  servidor.vence(VENCIDA);
  await avanzar(31_000);
  expect(app.ventas.verVentas().porEnviar.length).toBeGreaterThan(20);
  expect(soloVer()).toBe(true);
  expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
});

describe('las que esperan con 429', () => {
  it('seis horas esperando: no insiste sin parar; al activar salen todas, aunque se pierdan respuestas y muera a la mitad', async () => {
    const cola = colaDe(30, GASEOSA, LUNES);
    escribirVentasDeLa006({ cola });
    servidor.vence(VENCIDA);
    servidor.topeDeMarcadas = true;
    app = await encenderEntera();
    await avanzar(6 * HORA);
    expect(enCola()).toHaveLength(30);
    expect(guardadas()).toEqual([]);
    // Cada 30 segundos, dos como mucho.
    expect(servidor.enviadas().length).toBeLessThanOrEqual(2 * (6 * 120 + 2));

    servidor.activan(AL_DIA);
    servidor.responder('vender', 'normal', 'se_pierde', 'normal', 'se_pierde');
    await avanzar(30_000);
    app = await reencenderEntera(app);
    for (let i = 0; i < 6; i += 1) await avanzar(30_000);
    expect(enCola()).toEqual([]);
    expect(guardadas().sort()).toEqual(cola.map((v) => v.id).sort());
  });

  it('las de una bodega vencida no detienen las de otra del mismo celular', async () => {
    const deLaVencida = colaDe(6, GASEOSA, LUNES);
    const deLaOtra = colaDe(10, GASEOSA, LUNES).slice(6);
    escribirVentasDeLa006({ cola: deLaVencida });
    escribirVentasDeLa006({ cola: deLaOtra }, AJENA.bodega.id);
    almacen.set(
      'pases',
      JSON.stringify([
        ['900000001', TOKEN, SESION.bodega.id],
        ['900000002', AJENA.token, AJENA.bodega.id],
      ]),
    );
    let activa = false;
    alVender((_, suToken) => Promise.resolve(suToken === TOKEN && !activa ? tope() : null));
    // Nadie ha entrado: las entrega la pantalla de ingreso, cada una con su pase.
    app = await encenderCerrada();
    for (let i = 0; i < 6; i += 1) await avanzar(30_000);
    expect(guardadas().sort()).toEqual(deLaOtra.map((v) => v.id).sort());
    expect(enCola().sort()).toEqual(deLaVencida.map((v) => v.id).sort());
    activa = true;
    for (let i = 0; i < 4; i += 1) await avanzar(30_000);
    expect(enCola()).toEqual([]);
    expect(guardadas()).toHaveLength(10);
  });
});

it('con una venta a medias, ningún camino empieza otra: ni un disco que falla, ni cerrar la app', async () => {
  app = await encenderEntera();
  await llenar(app.ventas, [LECHE, 1]);
  servidor.vence(VENCIDA);
  await avanzar(31_000);
  expect(soloVer()).toBe(true);

  const niUna = () => {
    expect(app.ventas.verVentas().lineas).toEqual([]);
    expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
    expect(app.ventas.guardarPesada('a', PAPA, por(200))).toBe('sin_permiso');
    expect(app.ventas.guardarOtroMonto('b', centimos(200))).toBe('sin_permiso');
    app.ventas.seguirConLaVenta();
    app.ventas.cambiarCantidad(LECHE.id, 3);
    expect(app.ventas.verVentas().lineas).toEqual([]);
  };

  // El disco no deja guardarla: vuelve a estar a medias, la misma, y después se cobra una vez.
  falla.sinEspacio = true;
  const cobrando = app.ventas.confirmar(YAPE);
  expect(app.ventas.agregar(GASEOSA)).toBe('sin_permiso');
  expect(await terminar(cobrando)).toBe('fallo');
  expect(app.ventas.verVentas().lineas).toHaveLength(1);
  falla.sinEspacio = false;
  app = await reencenderEntera(app);
  expect(app.ventas.verVentas().lineas).toHaveLength(1);
  servidor.responder('vender', 'se_pierde');
  const id = await confirmada(app.ventas, YAPE);
  niUna();
  app = await reencenderEntera(app);
  niUna();
  await avanzar(31_000);
  expect(guardadas()).toEqual([id]);
  expect(enCola()).toEqual([]);
  niUna();
});

it('vaciar la venta a medias tampoco deja empezar otra', async () => {
  app = await encenderEntera();
  await llenar(app.ventas, [LECHE, 2]);
  servidor.vence(VENCIDA);
  await avanzar(31_000);
  app.ventas.cambiarCantidad(LECHE.id, 0);
  expect(app.ventas.verVentas().lineas).toEqual([]);
  expect(app.ventas.agregar(LECHE)).toBe('sin_permiso');
});
