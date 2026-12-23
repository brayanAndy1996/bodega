// `useVentasDelDia`: páginas, días y cuándo se pide otra vez (spec 009, CA-5, CA-6, CA-18, CA-20,
// CA-22 y CA-24; plan.md, «Contratos»; contrato/valores.md, «La lista» y «En el celular»). Lo usa
// una pantalla vacía: cómo se ve está en las pruebas de «Ventas».
import type { Producto } from '@mi-bodega/cliente';
import { router, Stack } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';
import { createElement } from 'react';

import {
  almacen,
  almacenado,
  avanzar,
  error,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { abrirCatalogo, verCatalogo } from '../productos/catalogo';
import { AJENA, correr, enElArchivo, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { recibido } from '../tests/expo-sqlite';
import { idDeVenta } from './tests/archivos';
import { AHORA, DIA_MS, lasHechas, MINUTO, muchasVentas, yaVendida } from './tests/hechas';
import {
  confirmada,
  efectivo,
  enVentas,
  irA,
  laVenta,
  LECHE,
  llevar,
  PAPA_3,
  type Pedida,
  pesa,
  terminar,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

/** Una función, para que si falta el archivo falle cada prueba y no todas a la vez. */
const elHook = () => jest.requireActual<typeof import('./useVentasDelDia')>('./useVentasDelDia');
type DelDia = ReturnType<ReturnType<typeof elHook>['useVentasDelDia']>;

const [HOY, AYER, ANTEAYER] = ['2026-12-22', '2026-12-21', '2026-12-20'];

let servidor: ReturnType<typeof prepararCelular>;
/** Lo que entregó en cada pintada. */
let pintadas: DelDia[];
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  pintadas = [];
});
afterEach(() => {
  // En ninguna pintada se repite una venta ni queda fuera de su sitio.
  for (const { ventas } of pintadas) {
    expect(new Set(ventas.map((v) => v.id)).size).toBe(ventas.length);
    const orden = ventas.map((v) => `${String(v.hora).padStart(15, '0')} ${v.id}`);
    expect(orden).toEqual([...orden].sort().reverse());
  }
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Ventas() {
  useCatalogo();
  pintadas.push(elHook().useVentasDelDia());
  return null;
}
const Otra = () => null;

/** Entra a «Ventas» con la sesión guardada. */
async function entrar() {
  almacen.set('sesion', JSON.stringify(SESION));
  await renderRouter({
    _layout: () => createElement(Stack),
    index: Ventas,
    otra: Otra,
    ingreso: Otra,
  });
  await correr();
}

const ver = () => pintadas.at(-1)!;
const ids = () => ver().ventas.map((v) => v.id);
const suma = () => ver().pagina?.suma;
const pedidas = () => servidor.de('listar_ventas').length;
/** La persona hace algo y la red contesta. */
async function hacer(que: (dia: DelDia) => void) {
  await act(() => que(ver()));
  await correr();
}
/** Del `n` más nuevo a 1, como salen de `muchasVentas`. */
const desdeLa = (n: number, hasta = 1) =>
  Array.from({ length: n - hasta + 1 }, (_, i) => idDeVenta(n - i));

const UNA: Pedida[] = [['otro', 100]];

describe('al entrar', () => {
  it('CA-5 · carga hoy: 3 ventas de la más nueva a la más antigua, y S/ 20.80', async () => {
    yaVendida(servidor, 1, 1700, [[LECHE, 1], ['otro', 1250]], { hora: AHORA - 3 * MINUTO });
    yaVendida(servidor, 2, 230, [['a', PAPA_3, pesa(677)]], {
      hora: AHORA - 2 * MINUTO,
      pago: efectivo(500),
    });
    yaVendida(servidor, 3, 150, [['otro', 150]], { hora: AHORA - MINUTO });
    await entrar();
    expect(pintadas[0]).toMatchObject({ estado: 'cargando', pagina: null, ventas: [] });
    expect(ver()).toMatchObject({
      estado: 'lista',
      pagina: {
        dia: HOY,
        hoy: HOY,
        suma: { ventas: 3, vendido: 2080, anuladas: 0, anulado: 0 },
        hay_mas: false,
      },
      ventas: [
        { id: idDeVenta(3), primero: 'Otro monto', lineas: 1, medio: 'yape_plin', total: 150 },
        { id: idDeVenta(2), primero: 'Papa amarilla', lineas: 1, medio: 'efectivo', total: 230 },
        { id: idDeVenta(1), primero: 'Leche Gloria 400 g', lineas: 2, total: 1700 },
      ],
    });
  });

  it('CA-22 · qué día es hoy lo dice el servidor: el pedido no lleva el del celular', async () => {
    await entrar();
    expect(servidor.paginasPedidas()[0]).toEqual([null, null]);
  });

  it('un día sin ventas es una lista vacía, no un error', async () => {
    await entrar();
    expect(ver()).toMatchObject({ estado: 'lista', ventas: [], pagina: { suma: { ventas: 0 } } });
  });
});

describe('CA-6 y CA-22 · traer más', () => {
  it('120 ventas: de 50 en 50, con la última recibida, y al final no pide más', async () => {
    muchasVentas(servidor, 120);
    await entrar();
    expect(ids()).toEqual(desdeLa(120, 71));
    await hacer((d) => d.traerMas());
    expect(ids()).toEqual(desdeLa(120, 21));
    await hacer((d) => d.traerMas());
    expect(ids()).toEqual(desdeLa(120));
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { hay_mas: false } });
    expect(suma()).toMatchObject({ ventas: 120, vendido: 12_000 });
    expect(servidor.paginasPedidas().map(([, despuesDe]) => despuesDe)).toEqual([
      null,
      idDeVenta(71),
      idDeVenta(21),
    ]);
    await hacer((d) => d.traerMas());
    expect(pedidas()).toBe(3);
  });

  it('dos avisos seguidos de que llegó al final piden una sola página', async () => {
    muchasVentas(servidor, 120);
    await entrar();
    await hacer((d) => {
      d.traerMas();
      d.traerMas();
    });
    expect(pedidas()).toBe(2);
    expect(ids()).toEqual(desdeLa(120, 21));
  });

  it('se salta lo que ya está', async () => {
    muchasVentas(servidor, 60);
    await entrar();
    // Las 5 últimas otra vez, y las 10 que faltan.
    const { cuerpo } = servidor.listaDe();
    const una = cuerpo.ventas[0]!;
    const faltan = desdeLa(10).map((id, i) => ({ ...una, id, hora: AHORA - (50 + i) * 1000 }));
    servidor.responder('listar_ventas', {
      status: 200,
      cuerpo: { ...cuerpo, ventas: [...cuerpo.ventas.slice(-5), ...faltan], hay_mas: false },
    });
    await hacer((d) => d.traerMas());
    expect(ids()).toEqual(desdeLa(60));
  });

  it('CA-6 · una atrasada que entra en medio no repite ni esconde otras', async () => {
    muchasVentas(servidor, 80);
    await entrar();
    yaVendida(servidor, 500, 100, UNA, { hora: AHORA - 1500 });
    await hacer((d) => d.traerMas());
    expect(ids().filter((id) => id !== idDeVenta(500))).toEqual(desdeLa(80));
    expect(suma()).toMatchObject({ ventas: 81, vendido: 8100 });
  });

  // plan.md, «Contratos»: lo que falló es la página siguiente; la lista sigue siendo buena.
  it.each<[string, Respuesta]>([
    ['sin internet', 'sin_conexion'],
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('si falla (%s), lo dice `masFallo`, `estado` no cambia y se puede probar', async (_, mala) => {
    muchasVentas(servidor, 60);
    await entrar();
    expect(ver().masFallo).toBe(false);
    servidor.responder('listar_ventas', mala);
    await hacer((d) => d.traerMas());
    expect(ver()).toMatchObject({ estado: 'lista', masFallo: true });
    expect(ids()).toEqual(desdeLa(60, 11));
    expect(suma()).toMatchObject({ ventas: 60 });
    await hacer((d) => d.traerMas());
    expect(ver()).toMatchObject({ estado: 'lista', masFallo: false });
    expect(ids()).toEqual(desdeLa(60));
  });

  it('`masFallo` no pasa a otro día', async () => {
    yaVendida(servidor, 500, 100, UNA, { hora: AHORA - DIA_MS });
    muchasVentas(servidor, 60);
    await entrar();
    servidor.responder('listar_ventas', 'sin_conexion');
    await hacer((d) => d.traerMas());
    expect(ver().masFallo).toBe(true);
    await hacer((d) => d.irA(AYER));
    expect(ver()).toMatchObject({ estado: 'lista', masFallo: false, pagina: { dia: AYER } });
  });

  it('2 000 ventas: 40 páginas y cada una una sola vez', async () => {
    muchasVentas(servidor, 2000);
    await entrar();
    for (let i = 0; i < 39; i += 1) await hacer((d) => d.traerMas());
    expect(ids()).toEqual(desdeLa(2000));
    expect(ver().pagina!.hay_mas).toBe(false);
    expect(pedidas()).toBe(40);
  }, 60_000);
});

describe('CA-22 · de un día a otro', () => {
  beforeEach(async () => {
    yaVendida(servidor, 1, 100, UNA, { hora: AHORA - 2 * DIA_MS });
    yaVendida(servidor, 2, 200, [['otro', 200]], { hora: AHORA - DIA_MS });
    yaVendida(servidor, 3, 300, [['otro', 300]], { hora: AHORA });
    await entrar();
  });

  it('va y vuelve con `anterior` y `siguiente`', async () => {
    expect(ver().pagina).toMatchObject({ dia: HOY, anterior: AYER, siguiente: null });
    await hacer((d) => d.irA(d.pagina!.anterior!));
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { dia: AYER, suma: { vendido: 200 } } });
    expect(ids()).toEqual([idDeVenta(2)]);
    await hacer((d) => d.irA(d.pagina!.anterior!));
    expect(ver().pagina).toMatchObject({ dia: ANTEAYER, anterior: null, siguiente: AYER });
    expect(ids()).toEqual([idDeVenta(1)]);
    await hacer((d) => d.irA(d.pagina!.siguiente!));
    expect(ids()).toEqual([idDeVenta(2)]);
  });

  it('mientras llega dice que está cargando', async () => {
    const soltar = servidor.retener('listar_ventas');
    await hacer((d) => d.irA(AYER));
    expect(ver().estado).toBe('cargando');
    soltar('normal');
    await correr();
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { dia: AYER } });
  });

  it('la respuesta tardía de otro día se descarta', async () => {
    const soltar = servidor.retener('listar_ventas');
    await hacer((d) => d.irA(AYER));
    await hacer((d) => d.irA(ANTEAYER));
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { dia: ANTEAYER } });
    soltar('normal');
    await correr();
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { dia: ANTEAYER } });
    expect(ids()).toEqual([idDeVenta(1)]);
  });

  it('y la segunda página de otro día, también', async () => {
    for (let n = 10; n < 70; n += 1) yaVendida(servidor, n, 100, UNA, { hora: AHORA + n });
    irA(AHORA + MINUTO);
    await hacer((d) => d.refrescar());
    const soltar = servidor.retener('listar_ventas');
    await hacer((d) => d.traerMas());
    await hacer((d) => d.irA(AYER));
    soltar('normal');
    await correr();
    expect(ver().pagina).toMatchObject({ dia: AYER, suma: { vendido: 200 } });
    expect(ids()).toEqual([idDeVenta(2)]);
  });

  it('refrescar pide el mismo día', async () => {
    await hacer((d) => d.irA(AYER));
    yaVendida(servidor, 4, 250, [['otro', 250]], { hora: AHORA - DIA_MS + MINUTO });
    await hacer((d) => d.refrescar());
    expect(servidor.paginasPedidas().at(-1)).toEqual([AYER, null]);
    expect(ids()).toEqual([idDeVenta(4), idDeVenta(2)]);
    expect(suma()).toMatchObject({ ventas: 2, vendido: 450 });
  });

  it('sin internet no mezcla las ventas de un día con la suma de otro', async () => {
    servidor.cortado = true;
    await hacer((d) => d.irA(AYER));
    expect(ver().estado).toBe('sin_conexion');
    expect([ver().pagina?.dia ?? null, ids()]).toEqual(
      ver().pagina ? [HOY, [idDeVenta(3)]] : [null, []],
    );
    servidor.cortado = false;
    await hacer((d) => d.irA(AYER));
    expect(ver()).toMatchObject({ estado: 'lista', pagina: { dia: AYER } });
    expect(ids()).toEqual([idDeVenta(2)]);
  });
});

describe('CA-18 · sin internet', () => {
  it('al entrar no hay nada que mostrar; «Probar de nuevo» la trae', async () => {
    muchasVentas(servidor, 3);
    servidor.cortado = true;
    await entrar();
    expect(ver()).toMatchObject({ estado: 'sin_conexion', pagina: null, ventas: [] });
    servidor.cortado = false;
    await hacer((d) => d.refrescar());
    expect(ver().estado).toBe('lista');
    expect(ids()).toEqual(desdeLa(3));
  });

  it('con la lista ya en pantalla, se queda', async () => {
    muchasVentas(servidor, 3);
    await entrar();
    servidor.cortado = true;
    await hacer((d) => d.refrescar());
    expect(ver()).toMatchObject({ estado: 'sin_conexion', pagina: { suma: { ventas: 3 } } });
    expect(ids()).toEqual(desdeLa(3));
  });

  it('un 503 o una respuesta que no se entiende es lo mismo', async () => {
    await entrar();
    for (const respuesta of [
      error(503, 'no_disponible', MENSAJE.noDisponible),
      { status: 200, texto: '<html></html>' },
    ]) {
      servidor.responder('listar_ventas', respuesta);
      await hacer((d) => d.refrescar());
      expect(ver().estado).toBe('sin_conexion');
      await hacer((d) => d.refrescar());
      expect(ver().estado).toBe('lista');
    }
  });
});

describe('cuándo pide otra vez la primera página', () => {
  /** Otro celular vende: solo se ve si se pide otra vez. */
  const llegaOtra = () => yaVendida(servidor, 900, 100, UNA, { hora: Date.now() });

  it('al volver a mostrar «Ventas»', async () => {
    muchasVentas(servidor, 2);
    await entrar();
    await act(() => router.push('/otra'));
    await correr();
    llegaOtra();
    await act(() => router.back());
    await correr();
    expect(ids()).toEqual([idDeVenta(900), ...desdeLa(2)]);
  });

  it('al volver a la app', async () => {
    muchasVentas(servidor, 2);
    await entrar();
    irA(AHORA + MINUTO);
    llegaOtra();
    await volverDelFondo(60);
    expect(ids()).toEqual([idDeVenta(900), ...desdeLa(2)]);
  });

  it('cuando una venta de este celular termina de enviarse', async () => {
    muchasVentas(servidor, 2);
    await entrar();
    servidor.cortado = true;
    await llevar(laVenta(), [LECHE, 1]);
    const id = await confirmada(laVenta(), YAPE);
    // CA-23: todavía no está en la suma.
    expect(ids()).toEqual(desdeLa(2));
    expect(suma()).toMatchObject({ ventas: 2, vendido: 200 });
    servidor.cortado = false;
    await avanzar(31_000);
    expect(laVenta().verVentas().porEnviar).toEqual([]);
    expect(ver().estado).toBe('lista');
    expect(ids()).toEqual([id, ...desdeLa(2)]);
    expect(suma()).toMatchObject({ ventas: 3, vendido: 650 });
  });

  it('no cada 30 segundos', async () => {
    await entrar();
    const antes = pedidas();
    await avanzar(5 * MINUTO);
    expect(servidor.de('listar_productos').length).toBeGreaterThan(9);
    expect(pedidas()).toBe(antes);
  });
});

describe('CA-20 · al anular', () => {
  const anular = async (id: string) => {
    const quedo = await terminar(lasHechas().anular(id));
    expect(quedo).toMatchObject({ estado: 'anulada' });
    await correr();
  };
  const anulada = (id: string) => ver().ventas.find((v) => v.id === id)?.anulada;

  it('la venta sigue en su lugar, anulada, y la suma baja sola', async () => {
    muchasVentas(servidor, 3);
    await entrar();
    await anular(idDeVenta(2));
    expect(ids()).toEqual(desdeLa(3));
    expect(ver().ventas.map((v) => v.anulada)).toEqual([false, true, false]);
    expect(suma()).toEqual({ ventas: 2, vendido: 200, anuladas: 1, anulado: 100 });
  });

  it('una de la segunda página nunca queda en la lista como si valiera', async () => {
    muchasVentas(servidor, 60);
    await entrar();
    await hacer((d) => d.traerMas());
    await anular(idDeVenta(5));
    expect(suma()).toMatchObject({ ventas: 59, anuladas: 1 });
    expect(anulada(idDeVenta(5))).not.toBe(false);
    if (ver().pagina!.hay_mas) await hacer((d) => d.traerMas());
    expect(ids()).toEqual(desdeLa(60));
    expect(anulada(idDeVenta(5))).toBe(true);
  });

  it('una página pedida antes de anular y que llega después no la deja como si valiera', async () => {
    muchasVentas(servidor, 3);
    await entrar();
    const vieja = servidor.listaDe();
    const soltar = servidor.retener('listar_ventas');
    await hacer((d) => d.refrescar());
    await anular(idDeVenta(2));
    soltar(vieja);
    await correr();
    expect(anulada(idDeVenta(2))).toBe(true);
    expect(suma()).toEqual({ ventas: 2, vendido: 200, anuladas: 1, anulado: 100 });
  });

  it('tampoco si es la segunda página y no hay señal para pedir la primera otra vez', async () => {
    muchasVentas(servidor, 60);
    await entrar();
    const vieja = servidor.listaDe(HOY, idDeVenta(11));
    const soltar = servidor.retener('listar_ventas');
    await hacer((d) => d.traerMas());
    servidor.responder('listar_ventas', 'sin_conexion');
    await anular(idDeVenta(5));
    soltar(vieja);
    await correr();
    expect(ids()).toEqual(desdeLa(60));
    expect(anulada(idDeVenta(5))).toBe(true);
    expect(anulada(idDeVenta(6))).toBe(false);
  });
});

describe('sin sesión, o con otra', () => {
  it('si el servidor cerró la sesión, se va al ingreso', async () => {
    muchasVentas(servidor, 1);
    servidor.responder('listar_ventas', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await entrar();
    await correr();
    expect(almacen.has('sesion')).toBe(false);
  });

  it('lo que llega tarde de otra cuenta no se muestra', async () => {
    muchasVentas(servidor, 3);
    const soltar = servidor.retener('listar_ventas');
    await entrar();
    almacen.set('sesion', JSON.stringify(AJENA));
    const deLaPrimera = servidor.listaDe();
    servidor.responder('listar_ventas', 'sin_conexion', 'sin_conexion', 'sin_conexion');
    await act(() => void abrirCatalogo(AJENA, laVenta().abrirVentas(AJENA)));
    await correr();
    soltar(deLaPrimera);
    await correr();
    expect(ver()).toMatchObject({ pagina: null, ventas: [] });
  });
});

it('CA-24 · nada de la lista ni de las ventas abiertas queda en el celular', async () => {
  const id = yaVendida(servidor, 77, 98_765, [['otro', 98_765]], { hora: AHORA - DIA_MS });
  // El nombre que tenía cuando se vendió solo está en la venta: el catálogo ya trae otro.
  servidor.productos = [...TIENDA_POR_KILO, { ...LECHE, id: idDeVenta(50), nombre: 'Nombre de antes' }];
  const otra = yaVendida(servidor, 78, 450, [[{ ...LECHE, id: idDeVenta(50) }, 1]], {
    hora: AHORA - DIA_MS,
  });
  servidor.otroCelular({ id: idDeVenta(50), nombre: 'Nombre nuevo' });
  const desde = recibido.length;
  await entrar();
  await hacer((d) => d.irA(AYER));
  expect(ids()).toEqual([otra, id]);
  expect(ver().ventas[0]!.primero).toBe('Nombre de antes');
  for (const una of [id, otra]) {
    await expect(terminar(lasHechas().abrirVenta(una))).resolves.toMatchObject({ estado: 'guardada' });
    await expect(terminar(lasHechas().anular(una))).resolves.toMatchObject({ estado: 'anulada' });
  }
  await correr();
  const guardado = [...recibido.slice(desde), ...almacenado, enElArchivo(), enVentas()].join('\n');
  expect(guardado).toContain('Nombre nuevo');
  for (const dato of [id, otra, 'Nombre de antes', '98765']) expect(guardado).not.toContain(dato);
  const enCatalogo = verCatalogo().productos.find((p: Producto) => p.id === idDeVenta(50));
  expect(enCatalogo).toMatchObject({ nombre: 'Nombre nuevo', stock: 24 });
});
