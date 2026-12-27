// «Ingreso» y «Ventas por enviar» en un celular al que le cerraron la sesión (spec 014, CA-16 a CA-19 y
// CA-24 a CA-26; contrato/valores.md, «Ingreso, con ventas en el celular» y «Ventas por enviar»). El envío
// por dentro, con cortes, en `ventas/entrega.test.ts`; las medidas, en `medidas-entrega.test.tsx`.
import type { DatosVenta } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';
import { useEffect } from 'react';

import { CARMEN, CLIENTES, rastrosDe } from '../clientes/tests/clientes';
import { AJENA, cerrarApp, correr } from '../productos/tests/catalogo';
import { dibujosALaVista } from '../productos/tests/pantallas';
import { colorDe, enRojo } from '../productos/tests/stock';
import { color } from '../diseno';
import { verCatalogo } from '../productos/catalogo';
import { noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006, filasDeCola, ventaGuardada } from '../ventas/tests/archivos';
import {
  AVISO_YA_ESTABAN,
  celularCerrado,
  DE_LA_ENTREGA,
  enIngreso,
  type Entrega,
  hayAvisoYaEstaban,
  IDS,
  laEntrega,
  NUMERO,
  PASE,
  PASE_ANTERIOR,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
  usarEntrega,
  yaGuardada,
  yaVista,
} from '../ventas/tests/marcadas';
import {
  arrancar,
  boton,
  botones,
  cerrar,
  leido,
  lineas,
  pulsar,
  seLee,
  vender,
  venta,
} from '../ventas/tests/pantallas';
import { TEXTO_007 } from '../ventas/tests/sin-senal';
import {
  confirmada,
  fiadoA,
  GASEOSA,
  irA,
  laVenta,
  LECHE,
  llevar,
  PAN,
  TIENDA,
  YAPE,
} from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  bloqueo,
  BODEGA,
  cambiarEstado,
  campo,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  llenarIngreso,
  MENSAJE,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  tocable,
  tocablesChicos,
  TOKEN,
  volverDelFondo,
} from './tests/apoyo';
import { CINCO_AJENOS, EL_23, SOLO_DEL_SERVIDOR } from './tests/celulares';
import { PIN, TEXTO_013 } from './tests/pantallas-celulares';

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
  servidor.productos = TIENDA;
  servidor.clientes = CLIENTES;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  // CA-25: el token no se ve, y no va en ninguna dirección.
  for (const suyo of [TOKEN, OTRO_TOKEN]) expect(expuestoEnAlgunLado(suyo)).toEqual([]);
  expect(servidor.pedidos.filter((p) => /[0-9a-f]{64}/.test(p.url))).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const enLaCola = () => filasDeCola().map((f) => f.id);
/** Las que ya están en las cuentas. En qué orden salieron no importa: la que falló va al final. */
const entraron = () => servidor.ventas().map((v) => v.id).sort();
const stock = () => servidor.producto(GASEOSA.id).stock;
const enviadas = () => servidor.enviadas().length;
/** Lo que se le pidió al servidor, menos las ventas. */
const loDemas = () => servidor.pedidos.map((p) => p.operacion).filter((o) => o !== 'vender');
const sinNada = () => expect(leido()).not.toMatch(DE_LA_ENTREGA);

async function volverAEntrar() {
  await llenarIngreso(NUMERO, PIN);
  await pulsar('Ingresar');
  await avanzar(1000);
  await tocable('Ajustes');
  await avanzar(1000);
}
async function sinSenalEnIngreso() {
  celularCerrado(servidor);
  servidor.cortado = true;
  const app = await enIngreso();
  await seLee(T.esperando(6));
  return app;
}

describe('CA-16 · «Ingreso» dice en qué va', () => {
  it('enviando, y al terminar «Listo», sin escribir el PIN ni pedir nada más', async () => {
    celularCerrado(servidor);
    const soltar = servidor.retener('vender');
    await enIngreso();
    await seLee(T.enviando(6));
    noDice('Listo.', 'Faltan enviar');
    soltar('normal');
    await avanzar(1000);
    await seLee(T.listo(6));
    noDice('Enviando', 'Faltan enviar');
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
    expect(loDemas()).toEqual([]);
  });

  it('con una sola, en singular', async () => {
    celularCerrado(servidor, SEIS.slice(0, 1));
    const soltar = servidor.retener('vender');
    await enIngreso();
    await seLee(T.enviandoUna);
    soltar('normal');
    await avanzar(1000);
    await seLee(T.listaUna);
    noDice('1 ventas', 'Se enviaron');
  });

  it('con una sola y sin internet, también', async () => {
    celularCerrado(servidor, SEIS.slice(0, 1));
    servidor.cortado = true;
    await enIngreso();
    await seLee(T.esperandoUna);
    noDice('Faltan enviar', '1 ventas');
  });

  it('sin conexión lo dice, y salen solas en 30 segundos cuando vuelve', async () => {
    await sinSenalEnIngreso();
    expect(enLaCola()).toEqual(IDS);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(T.listo(6));
    expect(entraron()).toEqual(IDS);
  });

  it('si el servidor no puede recibirlas, lo mismo: siguen ahí y salen después', async () => {
    celularCerrado(servidor);
    IDS.forEach((id) => servidor.trabadas.add(id));
    await enIngreso();
    await seLee(T.esperando(6));
    noDice('no entraron');
    servidor.trabadas.clear();
    await avanzar(61_000);
    await seLee(T.listo(6));
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
  });

  it('en segundo plano no envía; al volver a la app, enseguida', async () => {
    await sinSenalEnIngreso();
    await cambiarEstado('background');
    servidor.cortado = false;
    const antes = enviadas();
    await avanzar(5 * 60_000);
    expect(enviadas()).toBe(antes);
    await volverDelFondo(1);
    expect(entraron()).toEqual(IDS);
    await seLee(T.listo(6));
  });

  it('la tarjeta va en lugar del dibujo y del saludo, y encima de las casillas', async () => {
    await sinSenalEnIngreso();
    noDice('Hola de nuevo');
    expect(dibujosALaVista()).toEqual([]);
    const todo = leido();
    expect(todo.indexOf('Faltan enviar')).toBeLessThan(todo.indexOf('Tu celular'));
    await campo('Tu PIN');
  });

  it('sin ventas en el celular no dice nada: el dibujo y el saludo, como antes', async () => {
    celularCerrado(servidor, []);
    await enIngreso();
    await avanzar(31_000);
    await seLee('Hola de nuevo');
    sinNada();
    expect(dibujosALaVista()).toEqual(['tienda']);
    expect(servidor.pedidos).toEqual([]);
  });
});

describe('CA-16 y CA-26 · desde la sesión abierta hasta la última venta', () => {
  /** La app de la 013 dejó su pase sin bodega; vendió 6 sin señal, y la cierran desde otro celular. */
  async function vendioYLaCerraron(pases: unknown[]) {
    guardarSesion();
    almacen.set('pases', JSON.stringify(pases));
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cortado = true;
    const app = await arrancar(EL_23, '/inicio');
    await avanzar(1000);
    expect(enLaCola()).toEqual(IDS);
    servidor.cerrarEste(MENSAJE.otroCelular);
    servidor.cortado = false;
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    return app;
  }

  it.each<[string, unknown[]]>([
    ['con el pase de ahora', [PASE]],
    ['CA-26 · con el pase de la app anterior, que no decía su bodega', [PASE_ANTERIOR]],
    [
      'CA-26 · con el pase de otra persona además del suyo',
      [['911222333', '7a'.repeat(32)], PASE_ANTERIOR],
    ],
  ])('%s: dice por qué se cerró y que ya se enviaron', async (_, pases) => {
    await vendioYLaCerraron(pases);
    await seLee(MENSAJE.otroCelular, T.listo(6));
    const todo = leido();
    expect(todo.indexOf('Entraron con tu cuenta')).toBeLessThan(todo.indexOf('Listo.'));
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
    expect(servidor.entregadas().at(-1)).toEqual([IDS[5], TOKEN]);
  });

  it('CA-26 · al cerrarse, el pase recibe su bodega y los de otros quedan como estaban', async () => {
    const DE_OTRO = ['911222333', '7a'.repeat(32)];
    await vendioYLaCerraron([DE_OTRO, PASE_ANTERIOR]);
    expect(pasesGuardados()).toStrictEqual([DE_OTRO, PASE]);
  });

  it('CA-26 · con «Salir», también', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE_ANTERIOR]));
    await arrancar(EL_23, '/ajustes');
    await avanzar(500);
    await pulsar('Salir');
    await avanzar(1000);
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual([PASE]);
  });

  it('CA-19 · sin sesión no queda nada de la bodega a la vista ni guardado', async () => {
    await vendioYLaCerraron([PASE]);
    expect(verCatalogo()).toMatchObject({ productos: [], clientes: [] });
    expect(rastrosDe(CARMEN.nombre)).toEqual([]);
    noDice(BODEGA.nombre, GASEOSA.nombre);
  });

  it('«Ventas por enviar» abierta con sesión va a «Ingreso» al cerrarse, y entrega', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cortado = true;
    const app = await arrancar(EL_23, '/por-enviar');
    await avanzar(1000);
    await seLee('Faltan enviar 6 ventas');
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    servidor.cortado = false;
    await avanzar(60_000);
    expect(app.getPathname()).toBe('/ingreso');
    await seLee(SOLO_DEL_SERVIDOR, T.listo(6));
    expect(entraron()).toEqual(IDS);
  });
});

describe('CA-17 · la persona entra mientras se entregan', () => {
  it.each(['antes', 'después'] as const)(
    'la que iba en camino, guardada %s de entrar: cada una una vez',
    async (cuando) => {
      celularCerrado(servidor);
      const soltar = servidor.retener('vender');
      await enIngreso();
      await seLee(T.enviando(6));
      if (cuando === 'antes') {
        servidor.yaTenia(IDS[0]!, servidor.de('vender')[0]!.cuerpo as never);
      }
      await volverAEntrar();
      soltar('normal');
      await avanzar(61_000);
      expect(entraron()).toEqual(IDS);
      expect(stock()).toBe(18);
      expect(verCatalogo().productos.find((p) => p.id === GASEOSA.id)?.stock).toBe(18);
      expect(enLaCola()).toEqual([]);
      expect(venta().porEnviar).toEqual([]);
      // Salieron con la sesión nueva, y la primera, con las dos.
      expect(servidor.entregadas()).toEqual([
        [IDS[0], TOKEN],
        ...IDS.map((id) => [id, OTRO_TOKEN]),
      ]);
    },
  );

  it('un 401 que llega tarde no cierra la sesión nueva', async () => {
    celularCerrado(servidor);
    const soltar = servidor.retener('vender');
    await enIngreso();
    await volverAEntrar();
    soltar(error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    await avanzar(31_000);
    noDice(SOLO_DEL_SERVIDOR);
    expect(almacen.has('sesion')).toBe(true);
    expect(entraron()).toEqual(IDS);
  });

  it('la venta a medias sigue al volver a entrar', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    await arrancar(EL_23, '/inicio');
    await avanzar(500);
    await vender([PAN, 3]);
    await cerrar();
    escribirVentasDeLa006({ cola: SEIS });
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await arrancar(EL_23, '/inicio');
    await avanzar(31_000);
    await seLee(SOLO_DEL_SERVIDOR);
    await volverAEntrar();
    expect(lineas()).toEqual([[PAN.nombre, 3]]);
    expect(entraron()).toEqual(IDS);
  });
});

describe('CA-18 · con el PIN cambiado', () => {
  beforeEach(() => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
  });

  it('dice que se enviarán al entrar, no insiste, y al entrar salen todas una vez', async () => {
    await enIngreso();
    await seLee(T.alEntrar(6));
    noDice('cuando haya internet');
    await avanzar(5 * 60_000);
    expect(enviadas()).toBe(1);
    expect(enLaCola()).toEqual(IDS);
    await volverAEntrar();
    await avanzar(31_000);
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
  });

  it('volver de segundo plano no cuenta como abrir la app otra vez: no reintenta', async () => {
    await enIngreso();
    await seLee(T.alEntrar(6));
    for (let vez = 0; vez < 3; vez += 1) await volverDelFondo(600);
    await avanzar(61_000);
    expect(enviadas()).toBe(1);
    await seLee(T.alEntrar(6));
    // Cerrada del todo y abierta otra vez, sí.
    await cerrar();
    await enIngreso();
    expect(enviadas()).toBe(2);
    expect(enLaCola()).toEqual(IDS);
  });

  it('entra, vende sin señal y la cierran otra vez: empieza de nuevo, y cuenta solo lo de ahora', async () => {
    await enIngreso();
    await seLee(T.alEntrar(6));
    await volverAEntrar();
    await avanzar(31_000);
    expect(entraron()).toEqual(IDS);
    servidor.cortado = true;
    await llevar(laVenta(), [LECHE, 1]);
    const otra = await confirmada(laVenta(), YAPE);
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee(SOLO_DEL_SERVIDOR, T.listaUna);
    expect(entraron()).toEqual([...IDS, otra].sort());
  });

  it('al abrir la app otra vez lo sigue diciendo', async () => {
    await enIngreso();
    await cerrar();
    await enIngreso();
    await seLee(T.alEntrar(6));
    expect(enLaCola()).toEqual(IDS);
  });
});

it('CA-18 · con una sola y el PIN cambiado, en singular', async () => {
  celularCerrado(servidor, SEIS.slice(0, 1));
  servidor.olvidarToken(TOKEN);
  await enIngreso();
  await seLee(T.alEntrarUna);
  noDice('Faltan enviar', '1 ventas');
});

describe('CA-26 · ya estaba cerrada al actualizar la app: su pase no dice la bodega', () => {
  it('no se rompe nada, y las ventas salen al volver a entrar, una vez', async () => {
    celularCerrado(servidor, SEIS, [PASE_ANTERIOR]);
    await enIngreso();
    await avanzar(61_000);
    await campo('Tu PIN');
    expect(servidor.pedidos).toEqual([]);
    expect(enLaCola()).toEqual(IDS);
    expect(pasesGuardados()).toStrictEqual([PASE_ANTERIOR]);

    await volverAEntrar();
    await avanzar(31_000);
    // El pase de antes sigue sirviendo para ingresar.
    expect(servidor.de('ingresar').map((p) => p.cuerpo?.pase)).toEqual([TOKEN]);
    expect(servidor.entregadas()).toEqual(IDS.map((id) => [id, OTRO_TOKEN]));
    expect(entraron()).toEqual(IDS);
    expect(stock()).toBe(18);
    expect(enLaCola()).toEqual([]);
    expect(pasesGuardados()).toStrictEqual([[NUMERO, OTRO_TOKEN, BODEGA.id]]);
  });
});

describe('con otra cosa a la vista sigue enviando sin decirlo', () => {
  it('«Ya no entran más celulares»: al volver se ve la tarjeta', async () => {
    await sinSenalEnIngreso();
    servidor.cortado = false;
    servidor.celulares = CINCO_AJENOS;
    // Que no salgan antes de llegar a la lista.
    IDS.forEach((id) => servidor.trabadas.add(id));
    await llenarIngreso(NUMERO, PIN);
    await pulsar('Ingresar');
    await seLee(TEXTO_013.noEntran);
    sinNada();
    servidor.trabadas.clear();
    await avanzar(61_000);
    await seLee(TEXTO_013.noEntran);
    sinNada();
    expect(entraron()).toEqual(IDS);
    await pulsar('Volver');
    await seLee(T.listo(6));
  });

  it('con el PIN bloqueado, también', async () => {
    await sinSenalEnIngreso();
    servidor.cortado = false;
    IDS.forEach((id) => servidor.trabadas.add(id));
    servidor.responder('ingresar', bloqueo(120));
    await llenarIngreso(NUMERO, PIN);
    await pulsar('Ingresar');
    await seLee(MENSAJE.demasiados);
    sinNada();
    servidor.trabadas.clear();
    await avanzar(61_000);
    sinNada();
    expect(entraron()).toEqual(IDS);
  });
});

describe('CA-19 · las no aceptadas, desde «Ingreso»', () => {
  const DE_12 = ventaGuardada(8, 1200, [[GASEOSA, 4]], { hora: EL_23 - 3_600_000 });
  const FUERA = MENSAJE.fueraDePlazo;

  it('fuera de plazo: se avisa, y se abre con sus líneas y el mensaje del servidor', async () => {
    celularCerrado(servidor, [DE_12]);
    servidor.fueraDePlazo.add(DE_12.id);
    const app = await enIngreso();
    await seLee(T.noEntro);
    noDice('Hola de nuevo');
    await pulsar(/^1 venta de S\/\s12\.00 no entró a tus cuentas/);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas', '4 × Gaseosa 500 ml', FUERA);
    await seLee('Anótala en tu cuaderno.');
    // «Probar otra vez» vuelve al entrar.
    expect(botones('Probar otra vez')).toEqual([]);
    await avanzar(31_000);
    expect(app.getPathname()).toBe('/por-enviar');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ingreso');
    expect(loDemas()).toEqual([]);
    expect(entraron()).toEqual([]);
  });

  it('una de seis no entra: las otras cinco sí, y se dice la que no', async () => {
    celularCerrado(servidor);
    servidor.fueraDePlazo.add(IDS[2]!);
    await enIngreso();
    await seLee('1 venta de S/ 3.00 no entró a tus cuentas. Toca para verla.');
    noDice('Faltan enviar', T.listo(6));
    expect(entraron()).toEqual(IDS.filter((id) => id !== IDS[2]));
  });

  it('«Ya la anoté» la aparta, también en «Ingreso», y queda guardado', async () => {
    celularCerrado(servidor, [rechazada(8)]);
    const app = await enIngreso();
    await pulsar(/no entró a tus cuentas/);
    await pulsar('Ya la anoté');
    await seLee(TEXTO_007.pregunta);
    await pulsar('Sí, ya la anoté');
    await seLee(TEXTO_007.anotadas);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ingreso');
    await seLee('Hola de nuevo');
    sinNada();
    expect(filasDeCola()).toMatchObject([{ id: rechazada(8).id, datos: { anotada: true } }]);
  });

  it('un fiado dice solo «Fiado»: a quién ya no se sabe', async () => {
    celularCerrado(servidor, [rechazada(8, { pago: fiadoA(CARMEN) })]);
    await enIngreso(EL_23, '/por-enviar');
    await seLee('S/ 12.00 · Fiado');
    noDice(CARMEN.nombre, 'Fiado a');
  });

  it('dos o más, con su suma', async () => {
    celularCerrado(servidor, [rechazada(8), rechazada(9)]);
    await enIngreso();
    await seLee('2 ventas, S/ 24.00, no entraron a tus cuentas. Toca para verlas.');
  });

  it('las que faltan enviar también se abren sin sesión, y salen solas', async () => {
    celularCerrado(servidor);
    servidor.cortado = true;
    const app = await enIngreso(EL_23, '/por-enviar');
    await seLee('Ventas por enviar', 'Faltan enviar 6 ventas', 'S/ 18.00');
    servidor.cortado = false;
    await avanzar(31_000);
    expect(entraron()).toEqual(IDS);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(TEXTO_007.vacia);
    expect(loDemas()).toEqual([]);
  });

  it.each(['/inicio', '/productos', '/fiados', '/ventas', '/marcadas', '/ajustes', '/venta'])(
    'sin sesión, %s sigue sin mostrar nada de la bodega',
    async (ruta) => {
      celularCerrado(servidor);
      const app = await enIngreso(EL_23, ruta);
      await tocable('Empezar');
      expect(app.getPathname()).toBe('/');
      noDice(BODEGA.nombre, GASEOSA.nombre, 'S/');
      expect(loDemas()).toEqual([]);
    },
  );
});

describe('CA-24 · la que ya estaba en las cuentas', () => {
  const YA = MENSAJE.ventaYaGuardada;
  const yaEstaba = yaGuardada;

  /** Con la sesión abierta y esas ventas en `ventas.db`. */
  async function conSesion(cola: ReturnType<typeof rechazada>[], ruta: string) {
    guardarSesion();
    escribirVentasDeLa006({ cola });
    const app = await arrancar(EL_23, ruta);
    await avanzar(1000);
    return app;
  }

  it('se envía, el servidor ya la tenía con otros datos: no suma en «no entraron»', async () => {
    guardarSesion();
    servidor.cortado = true;
    const app = await arrancar(EL_23, '/inicio');
    await avanzar(500);
    await llevar(laVenta(), [LECHE, 1]);
    const id = await confirmada(laVenta(), YAPE);
    const { cuerpo } = servidor.de('vender')[0]!;
    servidor.yaTenia(id, { ...(cuerpo as unknown as DatosVenta), hora: EL_23 - 60_000 });
    servidor.cortado = false;
    await avanzar(31_000);
    expect(venta().noAceptadas).toMatchObject([{ id, enCuentas: true }]);
    noDice('no entró a tus cuentas', 'no entraron');
    await act(() => router.push('/por-enviar'));
    await avanzar(500);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(T.yaEstaba, '1 × Leche Gloria 400 g');
  });

  it('con sesión: dice cuál vale, la abre, y no pide el cuaderno', async () => {
    const app = await conSesion([yaEstaba(1)], '/por-enviar');
    await seLee(T.yaEstaba, 'S/ 3.00');
    noDice('cuaderno', 'no entró a tus cuentas', 'no entraron', YA);
    expect(botones('Probar otra vez')).toEqual([]);
    expect(botones('Ya la anoté')).toEqual([]);
    await pulsar(T.verLaQueVale);
    expect(app.getPathname()).toBe(`/ventas/${yaEstaba(1).id}`);
  });

  it('«Ya la vi» la aparta, sin preguntar por el cuaderno, y sigue apartada al abrir la app', async () => {
    await conSesion([yaEstaba(1)], '/por-enviar');
    await pulsar(T.yaLaVi);
    await avanzar(300);
    noDice('cuaderno', 'ya estaba en tus cuentas');
    expect(botones(T.yaLaVi)).toEqual([]);
    expect(filasDeCola()).toMatchObject([{ datos: { anotada: true, enCuentas: true } }]);
    await cerrar();
    await arrancar(EL_23, '/por-enviar');
    await avanzar(1000);
    noDice('ya estaba en tus cuentas');
  });

  it('con otra que de verdad no entró, cada una por su lado', async () => {
    await conSesion([yaEstaba(1), rechazada(8)], '/por-enviar');
    await seLee('1 venta de S/ 12.00 no entró a tus cuentas', T.yaEstaba);
    noDice('2 ventas', 'S/ 15.00');
    expect(botones('Ya la anoté')).toHaveLength(1);
    expect(botones(T.yaLaVi)).toHaveLength(1);
  });

  it.each(['/inicio', '/ajustes'])('en %s solo cuenta la que no entró', async (ruta) => {
    await conSesion([yaEstaba(1), rechazada(8)], ruta);
    await seLee('S/ 12.00');
    noDice('2 ventas', 'S/ 15.00');
  });

  it.each(['/inicio', '/ajustes'])('sola, en %s no se dice que no entró', async (ruta) => {
    await conSesion([yaEstaba(1)], ruta);
    noDice('no entró a tus cuentas', 'no entraron a tus cuentas');
  });

  it('sin sesión: no la anotes, y solo «Ya la vi»', async () => {
    celularCerrado(servidor, [yaEstaba(1)]);
    const app = await enIngreso();
    noDice('no entró a tus cuentas');
    await act(() => router.push('/por-enviar'));
    await avanzar(500);
    await seLee(T.yaEstabaSinSesion);
    noDice('Vale la de', 'cuaderno');
    expect(botones(T.verLaQueVale)).toEqual([]);
    await pulsar(T.yaLaVi);
    noDice('ya estaba en tus cuentas');
    expect(app.getPathname()).toBe('/por-enviar');
  });
});

describe('CA-24 · las que ya estaban en las cuentas, desde «Ingreso»', () => {
  it('una: en gris, en lugar del dibujo y del saludo, y al tocarla se abre', async () => {
    celularCerrado(servidor, [yaGuardada(1)]);
    const app = await enIngreso();
    await seLee(T.unaYaEstaba);
    noDice('Hola de nuevo', 'no entró', 'cuaderno', 'S/ 3.00');
    expect(dibujosALaVista()).toEqual([]);
    expect(enRojo()).toEqual([]);
    expect(colorDe(T.unaYaEstaba)).not.toBe(color.ambar);
    await pulsar(AVISO_YA_ESTABAN);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(T.yaEstabaSinSesion);
    expect(loDemas()).toEqual([]);
  });

  it('tres, en plural', async () => {
    celularCerrado(servidor, [yaGuardada(1), yaGuardada(2), yaGuardada(3)]);
    await enIngreso();
    await seLee(T.yaEstaban(3));
  });

  it('se toca con 48 puntos o más', async () => {
    celularCerrado(servidor, [yaGuardada(1)]);
    await enIngreso();
    await boton(AVISO_YA_ESTABAN);
    expect(tocablesChicos()).toEqual([]);
  });

  it('se sabe al entregar: las otras cinco entran, y se dice la que ya estaba', async () => {
    celularCerrado(servidor);
    servidor.yaTenia(IDS[2]!, {
      lineas: [{ modo: 'unidad', producto_id: GASEOSA.id, cantidad: 2, precio: 300 }],
      pago: { medio: 'tarjeta' },
      total: 600,
      hora: EL_23 - 600_000,
      reloj: EL_23,
    });
    await enIngreso();
    await seLee(T.unaYaEstaba);
    noDice('Faltan enviar', 'Falta enviar', 'no entró', T.listo(6));
    expect(entraron()).toEqual(IDS);
    expect(enLaCola()).toEqual([IDS[2]]);
  });

  it('con otra no aceptada manda el aviso de siempre', async () => {
    celularCerrado(servidor, [yaGuardada(1), rechazada(8)]);
    await enIngreso();
    await seLee(T.noEntro);
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('con ventas por enviar manda la tarjeta; cuando salen, se dice', async () => {
    celularCerrado(servidor, [yaGuardada(9), ...SEIS]);
    servidor.cortado = true;
    await enIngreso();
    await seLee(T.esperando(6));
    expect(hayAvisoYaEstaban()).toBe(false);
    servidor.cortado = false;
    await avanzar(31_000);
    await seLee(T.unaYaEstaba);
    noDice('Faltan enviar');
    expect(entraron()).toEqual(IDS);
  });

  it('si hay que volver a entrar para enviarlas, también manda la tarjeta', async () => {
    celularCerrado(servidor, [yaGuardada(9), ...SEIS]);
    servidor.olvidarToken(TOKEN);
    await enIngreso();
    await seLee(T.alEntrar(6));
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('con «Ya la vi» vuelve el saludo, también al abrir la app otra vez', async () => {
    celularCerrado(servidor, [yaGuardada(1)]);
    const app = await enIngreso();
    await pulsar(AVISO_YA_ESTABAN);
    await pulsar(T.yaLaVi);
    await seLee(TEXTO_007.vacia);
    noDice(TEXTO_007.anotadas);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ingreso');
    await seLee('Hola de nuevo');
    expect(hayAvisoYaEstaban()).toBe(false);
    await cerrar();
    await enIngreso();
    await seLee('Hola de nuevo');
    expect(hayAvisoYaEstaban()).toBe(false);
  });

  it('las que ya se habían apartado antes no se dicen', async () => {
    celularCerrado(servidor, [yaVista(1), yaVista(2)]);
    await enIngreso();
    await seLee('Hola de nuevo');
    expect(hayAvisoYaEstaban()).toBe(false);
    sinNada();
  });
});

describe('CA-25 · por un enlace', () => {
  it('«Ingreso» con la sesión abierta no la toca: ni la venta a medias ni lo que falta enviar', async () => {
    guardarSesion();
    almacen.set('pases', JSON.stringify([PASE]));
    escribirVentasDeLa006({ cola: SEIS });
    IDS.forEach((id) => servidor.trabadas.add(id));
    await arrancar(EL_23, '/inicio');
    await avanzar(500);
    await vender([PAN, 3]);
    await act(() => router.push('/ingreso'));
    await avanzar(61_000);
    expect(lineas()).toEqual([[PAN.nombre, 3]]);
    expect(venta().porEnviar).toHaveLength(6);
    expect(almacen.has('sesion')).toBe(true);
  });

  it('no dice nada de lo que traiga el enlace, ni entrega con otro token', async () => {
    celularCerrado(servidor);
    const AJENO = 'ab'.repeat(32);
    const app = await enIngreso(
      EL_23,
      `/ingreso?token=${AJENO}&bodega=${BODEGA.id}&faltan=99&estado=listo&entregadas=99`,
    );
    await seLee(T.listo(6));
    noDice('99');
    expect(servidor.entregadas().every(([, suyo]) => suyo === TOKEN)).toBe(true);
    expect(app.getPathnameWithParams()).not.toContain(TOKEN);
  });
});

describe('`useEntrega`', () => {
  let vistas: (Entrega | null)[];
  function Pantalla() {
    vistas.push(usarEntrega()());
    useEffect(() => void laEntrega().abrirEntrega(), []);
    return null;
  }
  const pintar = async () => {
    vistas = [];
    await renderRouter({ index: Pantalla });
    await correr();
  };

  it('sin nada que decir, `null`', async () => {
    celularCerrado(servidor, []);
    await pintar();
    expect(vistas.at(-1)).toBeNull();
  });

  it('cuenta las que faltan y las que entraron', async () => {
    celularCerrado(servidor);
    const primera = servidor.retener('vender');
    const segunda = servidor.retener('vender');
    await pintar();
    expect(vistas.at(-1)).toEqual({ estado: 'enviando', faltan: 6, alEntrar: 0, entregadas: 0 });
    primera('normal');
    await correr();
    expect(vistas.at(-1)).toEqual({ estado: 'enviando', faltan: 5, alEntrar: 0, entregadas: 1 });
    segunda('sin_conexion');
    await correr();
    expect(vistas.at(-1)).toEqual({ estado: 'esperando', faltan: 5, alEntrar: 0, entregadas: 1 });
  });

  it('todas: `listo`', async () => {
    celularCerrado(servidor);
    await pintar();
    await correr();
    expect(vistas.at(-1)).toEqual({ estado: 'listo', faltan: 0, alEntrar: 0, entregadas: 6 });
  });

  it('con 401: `al_entrar`', async () => {
    celularCerrado(servidor);
    servidor.olvidarToken(TOKEN);
    await pintar();
    expect(vistas.at(-1)).toEqual({ estado: 'al_entrar', faltan: 6, alEntrar: 6, entregadas: 0 });
  });

  it('con otras dos sin pase: cuenta aparte las que esperan, y es `al_entrar` solo si son todas', async () => {
    celularCerrado(servidor);
    unaDe(AJENA.bodega.id, 50);
    unaDe(AJENA.bodega.id, 51);
    const primera = servidor.retener('vender');
    const segunda = servidor.retener('vender');
    await pintar();
    expect(vistas.at(-1)).toEqual({ estado: 'enviando', faltan: 8, alEntrar: 2, entregadas: 0 });
    primera('normal');
    await correr();
    segunda('sin_conexion');
    await correr();
    expect(vistas.at(-1)).toEqual({ estado: 'esperando', faltan: 7, alEntrar: 2, entregadas: 1 });
    await avanzar(31_000);
    expect(vistas.at(-1)).toEqual({ estado: 'al_entrar', faltan: 2, alEntrar: 2, entregadas: 6 });
  });
});

it('la cola larga de tres días también sale desde «Ingreso»', async () => {
  servidor.productos = [{ ...GASEOSA, stock: 500 }];
  celularCerrado(servidor, colaDe(120, GASEOSA, EL_23));
  servidor.productos = [{ ...GASEOSA, stock: 500 }];
  await enIngreso();
  await avanzar(10_000);
  await seLee(T.listo(120));
  expect(servidor.ventas()).toHaveLength(120);
  expect(stock()).toBe(380);
});
