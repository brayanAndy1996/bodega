// Actualizar desde la app de la 006 o la 007 (spec 008, CA-24; contrato/valores.md, «En el
// celular: `ventas.db`»). El archivo se escribe aquí como lo dejaban aquellas apps: líneas sin
// `modo` ni `clave`, y las anotadas de la 007. Los cuerpos esperados están escritos a mano, letra
// por letra, como salían entonces. Sin pantallas; la lista y los 3 días están en
// `desde-la-006.test.ts`.
import type { DatosVenta } from '@mi-bodega/cliente';

import { error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  alLeer,
  type EnCola,
  escribirVentasDeLa006,
  filasDeCola,
  idDeVenta,
  textosGuardados,
  ventaGuardada,
} from './tests/archivos';
import { encender, type Proceso, reencender } from './tests/proceso';
import {
  comoSeGuardan,
  comoViajan,
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  linea,
  lineaDeLa006,
  llevar,
  PAN,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  terminar,
  TIENDA_POR_KILO,
  VELA,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const AHORA = Date.parse('2026-12-22T15:42:00Z');
const MINUTO = 60_000;

const A_MEDIAS = idDeVenta(1);
/** En la cola: S/ 15.00 en efectivo con un billete de 20, S/ 3.00 por Yape y S/ 9.00 con tarjeta. */
const EN_EFECTIVO = ventaGuardada(2, 1500, [[LECHE, 1], [GASEOSA, 3], [PAN, 5]], {
  hora: AHORA - 9 * MINUTO,
  pago: efectivo(2000),
});
/** Ya había entrado y la respuesta se perdió. */
const YA_ENTRO = ventaGuardada(3, 300, [[GASEOSA, 1]], { hora: AHORA - 8 * MINUTO });
const CON_TARJETA = ventaGuardada(4, 900, [[LECHE, 2]], {
  hora: AHORA - 7 * MINUTO,
  pago: { medio: 'tarjeta' },
});
/** El precio de entonces ya no es el de ahora, y así tiene que viajar. */
const DE_ANTES = {
  ...ventaGuardada(5, 180, [], { hora: AHORA - 6 * MINUTO }),
  lineas: [lineaDeLa006(VELA, 2, 90)],
};
const NO_ACEPTADA = ventaGuardada(6, 750, [[LECHE, 1], [GASEOSA, 1]], {
  hora: AHORA - 5 * MINUTO,
  rechazo: MENSAJE.productoNoExiste,
});
const ANOTADA: EnCola = {
  ...ventaGuardada(7, 60, [[PAN, 2]], { hora: AHORA - 4 * MINUTO, rechazo: MENSAJE.ventaInvalida }),
  anotada: true,
};
const COLA = [EN_EFECTIVO, YA_ENTRO, CON_TARJETA, DE_ANTES, NO_ACEPTADA, ANOTADA];

/** Los productos de esas líneas: `unProducto` 40, 23, 20 y 22. */
const ID = {
  leche: '00000000-0000-4000-9000-000000000040',
  gaseosa: '00000000-0000-4000-9000-000000000023',
  pan: '00000000-0000-4000-9000-000000000020',
  vela: '00000000-0000-4000-9000-000000000022',
};
/** Lo que enviaban aquellas apps por cada una, hasta `reloj`, que es el de cada intento. */
const CUERPOS: [string, string][] = [
  [
    EN_EFECTIVO.id,
    `{"lineas":[{"modo":"unidad","producto_id":"${ID.leche}","cantidad":1,"precio":450},` +
      `{"modo":"unidad","producto_id":"${ID.gaseosa}","cantidad":3,"precio":300},` +
      `{"modo":"unidad","producto_id":"${ID.pan}","cantidad":5,"precio":30}],` +
      `"pago":{"medio":"efectivo","paga_con":2000},"total":1500,"hora":${AHORA - 540_000},"reloj":`,
  ],
  [
    YA_ENTRO.id,
    `{"lineas":[{"modo":"unidad","producto_id":"${ID.gaseosa}","cantidad":1,"precio":300}],` +
      `"pago":{"medio":"yape_plin"},"total":300,"hora":${AHORA - 480_000},"reloj":`,
  ],
  [
    CON_TARJETA.id,
    `{"lineas":[{"modo":"unidad","producto_id":"${ID.leche}","cantidad":2,"precio":450}],` +
      `"pago":{"medio":"tarjeta"},"total":900,"hora":${AHORA - 420_000},"reloj":`,
  ],
  [
    DE_ANTES.id,
    `{"lineas":[{"modo":"unidad","producto_id":"${ID.vela}","cantidad":2,"precio":90}],` +
      `"pago":{"medio":"yape_plin"},"total":180,"hora":${AHORA - 360_000},"reloj":`,
  ],
];
const CUERPO_NO_ACEPTADA =
  `{"lineas":[{"modo":"unidad","producto_id":"${ID.leche}","cantidad":1,"precio":450},` +
  `{"modo":"unidad","producto_id":"${ID.gaseosa}","cantidad":1,"precio":300}],` +
  `"pago":{"medio":"yape_plin"},"total":750,"hora":${AHORA - 300_000},"reloj":`;

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  escribirVentasDeLa006({
    actual: {
      id: A_MEDIAS,
      lineas: [lineaDeLa006(LECHE, 2), lineaDeLa006(PAN, 4)],
      cambio: AHORA - 3 * MINUTO,
    },
    ultima: { total: 180, vuelto: 0, hora: DE_ANTES.hora },
    cola: COLA,
  });
  // La que ya había entrado, tal como la envió aquella app.
  servidor.yaTenia(YA_ENTRO.id, JSON.parse(`${CUERPOS[1]![1]}${AHORA}}`) as DatosVenta);
});
afterEach(async () => {
  falla.tras = null;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const guardadas = () => servidor.ventas().map((v) => v.id);
/** `[id, cuerpo]` de cada envío, con el cuerpo cortado en `reloj`, que solo es un número. */
const enviados = () =>
  servidor.de('vender').map((p): [string, string] => {
    expect(p.texto).toMatch(/"reloj":\d+\}$/);
    return [p.ruta.split('/').pop()!, p.texto.replace(/\d+\}$/, '')];
  });

/** Lo guardado, letra por letra. */
const archivo = () => [textosGuardados('actual'), textosGuardados('ultima'), textosGuardados('cola')];

it('se ve todo, por unidad, y abrir la app no reescribe nada', async () => {
  const antes = archivo();
  servidor.cortado = true;
  app = await encender();
  expect(ver()).toMatchObject({
    ultima: { total: 180, vuelto: 0, hora: DE_ANTES.hora },
    olvidada: null,
    ilegible: false,
  });
  expect(ver().lineas).toEqual([linea(LECHE, 2), linea(PAN, 4)]);
  expect(ver().porEnviar.map((v) => [v.id, v.total, v.lineas])).toEqual(
    [EN_EFECTIVO, YA_ENTRO, CON_TARJETA, DE_ANTES].map((v) => [v.id, v.total, alLeer(v.lineas)]),
  );
  expect(ver().noAceptadas.map((v) => [v.id, v.anotada, v.mensaje, v.lineas])).toEqual([
    [NO_ACEPTADA.id, false, MENSAJE.productoNoExiste, alLeer(NO_ACEPTADA.lineas)],
    [ANOTADA.id, true, MENSAJE.ventaInvalida, alLeer(ANOTADA.lineas)],
  ]);
  await terminar(app.ventas.enviarPendientes());
  app = await reencender(app);
  app.ventas.revisarVenta();
  await correr();
  expect(archivo()).toEqual(antes);
});

it('la cola se envía con el mismo cuerpo, letra por letra; la que ya entró no se repite', async () => {
  app = await encender();
  expect(enviados()).toEqual(CUERPOS);
  expect(servidor.ventas().map((v) => [v.id, v.total, v.marcas])).toEqual([
    [YA_ENTRO.id, 300, []],
    [EN_EFECTIVO.id, 1500, []],
    [CON_TARJETA.id, 900, []],
    [DE_ANTES.id, 180, ['precio_distinto']],
  ]);
  // 1 + 2 leches, 1 + 3 gaseosas y 5 panes: la que ya estaba movió una sola vez.
  expect([LECHE, GASEOSA, PAN].map((p) => servidor.producto(p.id).stock)).toEqual([21, 20, 41]);
  expect(ver().porEnviar).toEqual([]);
  expect(ver().noAceptadas.map((v) => v.id)).toEqual([NO_ACEPTADA.id, ANOTADA.id]);
  expect(filasDeCola().map((f) => f.id)).toEqual([NO_ACEPTADA.id, ANOTADA.id]);
  app = await reencender(app);
  expect(servidor.enviadas()).toHaveLength(4);
});

it('si primero no hay señal, cada intento repite el mismo cuerpo', async () => {
  servidor.cortado = true;
  app = await encender();
  app = await reencender(app);
  servidor.cortado = false;
  servidor.responder('vender', error(503, 'no_disponible', MENSAJE.noDisponible));
  await terminar(app.ventas.enviarPendientes());
  await terminar(app.ventas.enviarPendientes());
  const deLa = new Map(CUERPOS);
  expect(enviados().length).toBeGreaterThan(5);
  for (const [id, cuerpo] of enviados()) expect([id, cuerpo]).toEqual([id, deLa.get(id)]);
  expect(guardadas().sort()).toEqual(CUERPOS.map(([id]) => id));
});

it('«Probar otra vez» una no aceptada de antes la envía igual; la anotada sigue anotada', async () => {
  app = await encender();
  servidor.pedidos.length = 0;
  expect(await terminar(app.ventas.probarOtraVez(NO_ACEPTADA.id))).toBe('listo');
  expect(enviados()).toEqual([[NO_ACEPTADA.id, CUERPO_NO_ACEPTADA]]);
  expect(await terminar(app.ventas.probarOtraVez(ANOTADA.id))).toBe('fallo');
  expect(ver().noAceptadas).toMatchObject([{ id: ANOTADA.id, anotada: true }]);
});

describe('la venta a medias', () => {
  const CON_PAPA: Pedida[] = [
    [LECHE, 3],
    [PAN, 4],
    ['a', PAPA_3, por(200)],
    ['b', PAPA_3, pesa(677)],
    ['c', 305],
  ];

  it('sigue, se le agrega papa y se cobra con su identificador', async () => {
    servidor.cortado = true;
    app = await encender();
    await llevar(app.ventas, [LECHE, 1], ...CON_PAPA.slice(2));
    expect(ver().lineas).toEqual(comoSeGuardan(...CON_PAPA));
    // Desde que cambia, se guarda entera con la forma de ahora.
    const [guardada] = textosGuardados('actual');
    expect(JSON.parse(guardada!)).toMatchObject({ id: A_MEDIAS });
    expect((JSON.parse(guardada!) as { lineas: unknown }).lineas).toEqual(
      comoSeGuardan(...CON_PAPA),
    );
    app = await reencender(app);
    expect(ver().lineas).toEqual(comoSeGuardan(...CON_PAPA));

    // 13.50 + 1.20 + 2.00 + 2.37 + 3.05.
    expect(await confirmada(app.ventas, YAPE)).toBe(A_MEDIAS);
    servidor.cortado = false;
    await terminar(app.ventas.enviarPendientes());
    const llego = servidor.ventas().find((v) => v.id === A_MEDIAS)!;
    expect(llego).toMatchObject({ total: 2212, marcas: [] });
    expect(llego.datos.lineas).toEqual(comoViajan(...CON_PAPA));
    expect(servidor.producto(PAPA_3.id).stock).toBe(1752);
  });

  it('se quita, se cambia y se le usa otro precio como a cualquiera', async () => {
    servidor.cortado = true;
    app = await encender();
    expect(app.ventas.cambiarCantidad(PAN.id, 6)).toBe('listo');
    expect(app.ventas.usarPrecio({ ...LECHE, precio: 500 })).toBe('listo');
    expect(ver().lineas).toEqual([linea(LECHE, 2, 500), linea(PAN, 6)]);
    app.ventas.quitarLinea(LECHE.id);
    expect(ver().lineas).toEqual([linea(PAN, 6)]);
    await correr();
  });

  it('confirmada sin cambiarla, viaja como habría viajado', async () => {
    app = await encender();
    servidor.pedidos.length = 0;
    await confirmada(app.ventas, YAPE);
    expect(enviados()).toEqual([
      [
        A_MEDIAS,
        expect.stringMatching(
          new RegExp(
            `^{"lineas":\\[{"modo":"unidad","producto_id":"${ID.leche}","cantidad":2,"precio":450},` +
              `{"modo":"unidad","producto_id":"${ID.pan}","cantidad":4,"precio":30}\\],` +
              '"pago":{"medio":"yape_plin"},"total":1020,"hora":\\d+,"reloj":$',
          ),
        ) as string,
      ],
    ]);
  });
});

describe('la app nueva muere en medio de la actualización', () => {
  const PASOS = 60;
  const pasos = Array.from({ length: PASOS }, (_, i) => i);

  /** Abre, agrega papa, confirma y envía; muere tras esas operaciones. */
  async function morir(operaciones: number, respuesta: 'normal' | 'se_pierde') {
    servidor.responder('vender', respuesta);
    falla.tras = operaciones;
    app = await encender();
    await llevar(app.ventas, ['a', PAPA_3, por(200)]);
    const resultado = await terminar(app.ventas.confirmar(YAPE));
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return { resultado, sobraron };
  }

  describe.each(['normal', 'se_pierde'] as const)('primera respuesta: %s', (respuesta) => {
    it.each(pasos)('tras %i operaciones: nada se pierde, se repite ni cambia', async (operaciones) => {
      const { resultado, sobraron } = await morir(operaciones, respuesta);
      servidor.cortado = true;
      app = await encender();
      expect(ver().ilegible).toBe(false);
      const aMedias = ver().lineas;
      if (aMedias.length > 0) {
        expect(typeof resultado).not.toBe('object');
        const antes: Pedida[] = [[LECHE, 2], [PAN, 4]];
        expect([
          comoSeGuardan(...antes),
          comoSeGuardan(...antes, ['a', PAPA_3, por(200)]),
        ]).toContainEqual(aMedias);
        expect(await confirmada(app.ventas, YAPE)).toBe(A_MEDIAS);
      }
      expect(ver().noAceptadas.map((v) => [v.id, v.anotada])).toEqual([
        [NO_ACEPTADA.id, false],
        [ANOTADA.id, true],
      ]);
      servidor.cortado = false;
      await terminar(app.ventas.enviarPendientes());
      await terminar(app.ventas.enviarPendientes());

      expect(ver()).toMatchObject({ lineas: [], porEnviar: [], ilegible: false });
      expect(guardadas().sort()).toEqual([A_MEDIAS, ...CUERPOS.map(([id]) => id)]);
      const deLa = new Map(CUERPOS);
      for (const [id, cuerpo] of enviados()) {
        if (id !== A_MEDIAS) expect([id, cuerpo]).toEqual([id, deLa.get(id)]);
      }
      // Con papa, 9.00 + 1.20 + 2.00; sin ella, si murió antes de guardarla.
      const suya = servidor.ventas().find((v) => v.id === A_MEDIAS)!;
      const conPapa = suya.datos.lineas.length === 3;
      expect([suya.total, suya.marcas]).toEqual([conPapa ? 1220 : 1020, []]);
      expect(servidor.producto(PAPA_3.id).stock).toBe(conPapa ? 2429 : 3000);
      if (operaciones === PASOS - 1) {
        expect(typeof resultado).toBe('object');
        expect(sobraron).toBeGreaterThan(0);
        expect(conPapa).toBe(true);
      }
    });
  });
});
