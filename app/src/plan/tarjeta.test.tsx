// La tarjeta de «Solo ver» en «Inicio» y «Escanear», y la venta a medias (spec 022, CA-14, CA-16, CA-17 y CA-19;
// contrato/valores.md, «La app en «Solo ver»» y «Textos»; docs/diseno 02m y 03h).
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  elementosTocables,
  error,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { DIA, HORA } from '../productos/tests/conexion';
import { camaraEncendida } from '../productos/tests/pantallas';
import { nombreLeido } from '../productos/tests/stock';
import { diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { TEXTO_014, unaMarcada } from '../ventas/tests/marcadas';
import {
  arrancar,
  BARRA,
  botones,
  cerrar,
  confirmar,
  escanear,
  HOY,
  HUEVO,
  irACobrar,
  lineas,
  pulsar,
  seLee,
  vender,
} from '../ventas/tests/pantallas';
import { hayCasilla, noAceptada, TEXTO_007 } from '../ventas/tests/sin-senal';
import { GASEOSA, irA, LECHE, laVenta, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrir, abrirVencida, abrirVencidaSinInternet, enterarse, T } from './tests/apoyo';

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
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LISTA = [...TIENDA_POR_KILO, HUEVO];
const BUSCAR = 'Buscar por nombre o código';
/** Nada de lo de vender: ni la cuadrícula, ni «Lo más vendido», ni buscar. */
function sinLoDeVender() {
  expect(botones(/^Agregar /)).toEqual([]);
  expect(hayCasilla(BUSCAR)).toBe(0);
  noDice('Sin código de barras', 'Lo más vendido', 'Toca para agregar');
}

describe('CA-14 · «Inicio»', () => {
  it('al dueño: la tarjeta con la fecha y sus dos botones; debajo, «Hoy vendiste»', async () => {
    servidor.resumen = elMartes();
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    diceEnOrden(
      T.titulo, T.dueno, T.verMiPlan, T.probar, 'Hoy vendiste', 'S/ 57.50', 'Ver resumen', 'Ver ventas',
    );
    noDice(T.todaviaNo, T.conectate, T.noEsDueno);
    sinLoDeVender();
    // La barra y lo de arriba siguen.
    for (const nombre of [...BARRA, 'Ajustes']) expect(botones(nombre)).toHaveLength(1);
  });

  it('«Ver mi plan», «Ver ventas» y «Ver resumen» abren lo suyo', async () => {
    servidor.resumen = elMartes();
    const app = await abrirVencida(servidor, '/inicio', LISTA);
    for (const [boton, ruta] of [
      [T.verMiPlan, '/mi-plan'],
      ['Ver ventas', '/ventas'],
      ['Ver resumen', '/resumen'],
    ] as const) {
      await pulsar(boton);
      expect(app.getPathname()).toBe(ruta);
      await pulsar(ruta === '/resumen' ? /^(Volver|Inicio)$/ : 'Volver');
      expect(app.getPathname()).toBe('/inicio');
    }
  });

  it('sin saber la fecha, lo dice sin ella', async () => {
    const noLlega = error(503, 'no_disponible', MENSAJE.noDisponible);
    servidor.responder('ver_suscripcion', ...Array.from({ length: 9 }, () => noLlega));
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo, T.duenoSinFecha);
    noDice('el 6 de febrero');
    expect([hayBoton(T.verMiPlan), hayBoton(T.probar)]).toEqual([true, true]);
  });

  it('a quien no es el dueño: ni el plan, ni la fecha, ni «Ver mi plan»', async () => {
    servidor.esVendedor = true;
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo, T.noEsDueno);
    noDice('Tu plan', 'febrero', 'Negocio');
    expect([hayBoton(T.verMiPlan), hayBoton(T.probar)]).toEqual([false, true]);
    sinLoDeVender();
  });

  it('mientras no se sabe si es el dueño, lo del dueño sin fecha; con el 403, lo otro', async () => {
    servidor.esVendedor = true;
    // Al enterarse de `solo_ver` se puede pedir otra vez: ninguno contesta todavía.
    const pedidos = [1, 2, 3].map(() => servidor.retener('ver_suscripcion'));
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo, T.duenoSinFecha);
    noDice(T.noEsDueno);
    expect([hayBoton(T.verMiPlan), hayBoton(T.probar)]).toEqual([true, true]);
    pedidos.forEach((soltar) => soltar('normal'));
    await avanzar(300);
    await seLee(T.titulo, T.noEsDueno);
    noDice('Tu plan');
    expect([hayBoton(T.verMiPlan), hayBoton(T.probar)]).toEqual([false, true]);
  });

  it('sin ventas de hoy ni cifras, «Ver ventas» sigue', async () => {
    const app = await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    await pulsar(/Ver ventas$/);
    expect(app.getPathname()).toBe('/ventas');
  });
});

describe('CA-17 · «Probar de nuevo»', () => {
  it('si sigue, lo dice; si ya se activó, «Inicio» vuelve enseguida', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    const antes = servidor.desdes().length;
    await pulsar(T.probar);
    await seLee(T.todaviaNo);
    expect(servidor.desdes().length).toBe(antes + 1);
    servidor.activan(AL_DIA);
    await pulsar(T.probar);
    noDice(T.titulo, T.todaviaNo);
    expect(botones(/^Agregar Huevo/)).toHaveLength(1);
  });

  it('el de quien no es el dueño: si sigue, lo dice; si ya se activó, vuelve enseguida', async () => {
    servidor.esVendedor = true;
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo, T.noEsDueno);
    await pulsar(T.probar);
    await seLee(T.noEsDueno, T.todaviaNo);
    expect(hayBoton(T.verMiPlan)).toBe(false);
    servidor.activan(AL_DIA);
    await pulsar(T.probar);
    noDice(T.titulo, T.todaviaNo);
    expect(botones(/^Agregar Huevo/)).toHaveLength(1);
  });

  it('activada, «Inicio» vuelve solo en 30 segundos o menos', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    servidor.activan(AL_DIA);
    await avanzar(30_000);
    noDice(T.titulo);
    await vender([HUEVO, 1]);
    expect(lineas()).toEqual([['Huevo', 1]]);
  });

  it('sin internet dice qué hace falta, sin haber tocado nada, y también al tocar', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    servidor.cortado = true;
    await enterarse();
    // La fecha ya se sabía.
    await seLee(T.titulo, T.dueno, T.conectate);
    await pulsar(T.probar);
    await seLee(T.conectate);
    noDice(T.todaviaNo);
  });
});

describe('CA-14 y CA-17 · abierta sin internet', () => {
  it('sigue la tarjeta, y manda sobre «Conéctate para seguir vendiendo»', async () => {
    await abrirVencidaSinInternet(servidor, '/inicio', { lista: LISTA, ahora: HOY + 80 * HORA });
    await seLee(T.titulo, T.duenoSinFecha, T.conectate);
    noDice(TEXTO_007.tituloDias, 'días sin internet');
    sinLoDeVender();
  });

  it('manda también sobre el reloj', async () => {
    await abrirVencidaSinInternet(servidor, '/inicio', { lista: LISTA, ahora: HOY - 2 * DIA });
    await seLee(T.titulo, T.conectate);
    noDice(TEXTO_007.tituloReloj);
  });
});

describe('CA-14 · «Faltan enviar N ventas» en «Inicio»', () => {
  const FALTAN = /^Faltan enviar 3 ventas/;
  const conCola = () => escribirVentasDeLa006({ cola: colaDe(3, GASEOSA, HOY) });

  it.each([
    ['con internet, esperando a que se active', false],
    ['sin internet', true],
  ])('%s: debajo de la tarjeta, y al tocarlo se abren', async (_, cortado) => {
    servidor.resumen = elMartes();
    servidor.topeDeMarcadas = true;
    conCola();
    const app = await abrirVencida(servidor, '/inicio', LISTA);
    servidor.cortado = cortado;
    await enterarse();
    diceEnOrden(T.titulo, T.probar, 'Faltan enviar 3 ventas');
    diceEnOrden(T.titulo, T.probar, 'Hoy vendiste');
    expect(botones(FALTAN)).toHaveLength(1);
    await pulsar(FALTAN);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('sin ninguna, no sale; cuando entran, se va', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    noDice('enviar');
    await cerrar();
    conCola();
    servidor.topeDeMarcadas = true;
    await arrancar(HOY);
    await enterarse();
    expect(botones(FALTAN)).toHaveLength(1);
    servidor.topeDeMarcadas = false;
    await enterarse();
    await seLee(T.titulo);
    noDice('Faltan enviar');
    expect(servidor.ventas()).toHaveLength(3);
  });
});

describe('CA-14 · los otros avisos de ventas en «Inicio»', () => {
  const NO_ENTRO = '1 venta de S/ 12.00 no entró a tus cuentas. Toca para verla.';
  const POR_REVISAR = TEXTO_014.porRevisar(2);
  const dosMarcadas = () =>
    (servidor.marcadas = [1, 2].map((n) => unaMarcada(n, {}, [{ motivo: 'en_solo_ver' }])));

  it.each<[string, string, string, () => void]>([
    [
      'las que no entraron a tus cuentas',
      NO_ENTRO,
      '/por-enviar',
      () => escribirVentasDeLa006({ cola: [noAceptada(1, HOY)] }),
    ],
    ['las que hay por revisar', POR_REVISAR, '/marcadas', dosMarcadas],
  ])('%s: debajo de la tarjeta, con el texto y el destino de siempre', async (_, texto, ruta, poner) => {
    servidor.resumen = elMartes();
    poner();
    const app = await abrirVencida(servidor, '/inicio', LISTA);
    diceEnOrden(T.titulo, T.probar, texto);
    expect(botones(texto)).toHaveLength(1);
    await pulsar(texto);
    expect(app.getPathname()).toBe(ruta);
  });

  it('los tres a la vez, cada uno una vez', async () => {
    servidor.topeDeMarcadas = true;
    dosMarcadas();
    escribirVentasDeLa006({ cola: [noAceptada(9, HOY), ...colaDe(3, GASEOSA, HOY)] });
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    for (const aviso of [NO_ENTRO, POR_REVISAR, /^Faltan enviar 3 ventas/]) {
      expect([String(aviso), botones(aviso).length]).toEqual([String(aviso), 1]);
    }
  });

  it('si no hay, no salen; tampoco con las marcadas ya revisadas', async () => {
    dosMarcadas();
    servidor.revisadasHasta = 2;
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.titulo);
    noDice('no entró', 'no entraron', 'por revisar');
  });
});

describe('CA-14 · «Escanear»', () => {
  it('en lugar de la cámara, la tarjeta: ni se enciende ni lee', async () => {
    servidor.resumen = elMartes();
    await abrirVencida(servidor, '/escanear', LISTA);
    await seLee(T.titulo, T.dueno);
    expect([hayBoton(T.verMiPlan), hayBoton(T.probar)]).toEqual([true, true]);
    expect(camaraEncendida()).toBe(false);
    noDice('Apunta al código de barras', 'Escribir el número', 'Hoy vendiste');
    servidor.activan(AL_DIA);
    await enterarse();
    noDice(T.titulo);
    expect(camaraEncendida()).toBe(true);
    await escanear(LECHE);
    expect(lineas()).toEqual([['Leche Gloria 400 g', 1]]);
  });

  it('si vence con la cámara abierta, se apaga', async () => {
    await abrir(servidor, '/escanear', LISTA);
    expect(camaraEncendida()).toBe(true);
    servidor.vence(VENCIDA);
    await enterarse();
    await seLee(T.titulo);
    expect(camaraEncendida()).toBe(false);
  });

  it('a quien no es el dueño, su texto', async () => {
    servidor.esVendedor = true;
    await abrirVencida(servidor, '/escanear', LISTA);
    await seLee(T.titulo, T.noEsDueno);
    expect(hayBoton(T.verMiPlan)).toBe(false);
  });
});

describe('CA-16 · vencer con una venta a medias', () => {
  it('se dice, se sigue y se cobra; entra una vez, y la siguiente no empieza', async () => {
    await abrir(servidor, '/inicio', LISTA);
    await vender([LECHE, 2]);
    servidor.vence(VENCIDA);
    await enterarse();
    await seLee(T.termina, 'Ver venta · S/ 9.00');
    noDice(T.titulo, TEXTO_007.termina, 'Tu plan terminó');
    // Lo de vender sigue mientras tanto.
    await pulsar(/^Agregar Huevo/);
    await irACobrar();
    noDice(T.titulo, 'Tu plan');
    await confirmar();
    expect(servidor.ventas()).toHaveLength(1);
    expect(servidor.ventas()[0]).toMatchObject({ total: 970 });
    expect(servidor.enviadas()).toHaveLength(1);
    await pulsar('Nueva venta');
    await seLee(T.titulo);
    expect(camaraEncendida()).toBe(false);
    await pulsar('Volver');
    await seLee(T.titulo);
    expect(laVenta().agregar(LECHE)).toBe('sin_permiso');
  });

  /** Ni él ni nada de lo que lo contiene se toca. */
  const seToca = (texto: string) => {
    const tocables = elementosTocables().map(nombreLeido);
    return tocables.some((nombre) => nombre.includes(texto));
  };
  async function aMedias() {
    const app = await abrir(servidor, '/inicio', LISTA);
    await vender([LECHE, 1]);
    servidor.vence(VENCIDA);
    await enterarse();
    await seLee(T.termina);
    return app;
  }

  it('«Termina esta venta…» no es un botón ni lleva a otra pantalla', async () => {
    const app = await aMedias();
    expect([botones(/Termina esta venta/).length, seToca('Termina esta venta')]).toEqual([0, false]);
    await fireEvent.press(screen.getByText(/^Termina esta venta/));
    await avanzar(300);
    expect(app.getPathname()).toBe('/inicio');
  });

  it.each([
    ['con internet', false],
    ['sin internet', true],
  ])('con ventas por enviar, %s: tampoco, y «Faltan enviar» va aparte y sí las abre', async (_, cortado) => {
    const cola = colaDe(3, GASEOSA, HOY);
    cola.forEach(({ id }) => servidor.trabadas.add(id));
    escribirVentasDeLa006({ cola });
    const app = await aMedias();
    servidor.cortado = cortado;
    await enterarse();
    await seLee(T.termina);
    expect([botones(/Termina esta venta/).length, seToca('Termina esta venta')]).toEqual([0, false]);
    await fireEvent.press(screen.getByText(/^Termina esta venta/));
    await avanzar(300);
    expect(app.getPathname()).toBe('/inicio');
    expect(botones(/^Faltan enviar 3 ventas/)).toHaveLength(1);
    await pulsar(/^Faltan enviar 3 ventas/);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('en «Escanear» se le sigue agregando', async () => {
    await abrir(servidor, '/escanear', LISTA);
    await escanear(LECHE);
    servidor.vence(VENCIDA);
    await enterarse();
    noDice(T.titulo);
    expect(camaraEncendida()).toBe(true);
    await escanear(LECHE);
    expect(lineas()).toEqual([['Leche Gloria 400 g', 2]]);
    // Y al vaciarla ya no se empieza otra.
    laVenta().vaciar();
    await enterarse();
    await seLee(T.titulo);
  });

  it('sin internet dice lo mismo, y no que se conecte para empezar otra', async () => {
    await abrir(servidor, '/inicio', LISTA);
    await vender([LECHE, 1]);
    servidor.vence(VENCIDA);
    await enterarse();
    servidor.cortado = true;
    await enterarse();
    await seLee(T.termina);
    noDice(TEXTO_007.termina, 'Puedes seguir vendiendo');
  });
});
