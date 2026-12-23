// Escanear uno por kilo (spec 008, CA-14, CA-15, CA-20, CA-26, CA-27 y CA-28; plan.md,
// «Pantallas»; valores.md, «Escanear uno por kilo»).
import { screen } from 'expo-router/testing-library';

import { avanzar, escribir, prepararCelular, tocable, tocar } from '../acceso/tests/apoyo';
import { camaraEncendida } from '../productos/tests/pantallas';
import { dibujos, enfocar } from '../tests/expo-camera';
import {
  AGREGAR,
  BODEGA_KILO,
  botonAtras,
  casilla,
  cerrarHoja,
  escritoEn,
  guardar,
  hayHoja,
  ladoMarcado,
  MONTO,
  PAPA_P,
  PESO,
  peso,
  porMontoLado,
  porPeso,
  QUESO_P,
  soles,
  teclear,
  tocarFuera,
} from './tests/hojas';
import {
  abrirInicio,
  boton,
  botones,
  elegir,
  escanear,
  irAEscanear,
  leido,
  lineas,
  pulsar,
  seLee,
  vender,
  venderDeTodo,
  VER_VENTA,
  vibraciones,
} from './tests/pantallas';
import { irA, LECHE, por, TRES_HORAS } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** La tarjeta verde. La línea de «En esta venta» sigue además con su importe. */
const VERDE = /^Papa amarilla, 0\.\d+\skg · S\/\s3\.50 el kilo$/;
const QUITAR = /^Quitar($| Papa amarilla)/;

async function escaner(lista = BODEGA_KILO) {
  const app = await abrirInicio(servidor, lista);
  await irAEscanear();
  return app;
}

/** La cámara lee ese código cada 100 ms durante ese rato, como con la etiqueta delante. */
async function delante(codigo: string, ms: number) {
  for (let i = 0; i < ms / 100; i += 1) {
    await enfocar(codigo, 'ean13', 3);
    await avanzar(100);
  }
}

describe('plan.md · uno por kilo abre la hoja', () => {
  it('con una vibración; ya no hay «Todavía no se puede…» y la venta no empieza', async () => {
    const vibro = vibraciones();
    const app = await escaner();
    await escanear(PAPA_P);
    await casilla(MONTO);
    expect(await ladoMarcado()).toBe('monto');
    await seLee('Papa amarilla', 'S/ 3.50 el kilo · quedan 2.5 kg');
    expect(leido()).not.toContain('Todavía no se puede');
    expect(vibro()).toEqual(['entró']);
    expect(lineas()).toEqual([]);
    expect(app.getPathname()).toBe('/escanear');
    expect(camaraEncendida()).toBe(true);
  });

  it('«Escribir el número» abre la misma hoja', async () => {
    await escaner();
    await tocar('Escribir el número');
    await escribir('Número del código', PAPA_P.codigo);
    await pulsar('Buscar');
    await casilla(MONTO);
    await elegir(soles('S/ 2'));
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { monto: 200 }]]);
  });

  it('CA-14 · «2 soles» son 2 toques después de escanear: la tarjeta verde, sin vibrar', async () => {
    const vibro = vibraciones();
    await escaner();
    await vender([LECHE, 1]);
    await escanear(PAPA_P);
    vibro();
    await elegir(soles('S/ 2'));
    await seLee('Pesa 0.571 kg');
    await guardar();
    expect(vibro()).toEqual([]);
    expect(hayHoja()).toBe(0);
    await boton(VERDE);
    await seLee('0.571 kg · S/ 3.50 el kilo', 'Va S/ 2.00', 'En esta venta', '2 productos');
    await boton(QUITAR);
    await boton(/^Ver venta · S\/\s6\.50$/);
    expect(leido()).not.toMatch(/Van \d/);
  });

  it.each([
    ['medio kilo son 3 toques', ['½ kilo'], 500],
    ['1 kilo y cuarto son 4', ['1 kilo', '¼ kilo'], 1250],
  ])('CA-15 · después de escanear, %s', async (_, atajos, gramos) => {
    await escaner();
    await escanear(PAPA_P);
    await porPeso();
    for (const atajo of atajos) await elegir(peso(atajo));
    await guardar();
    expect(lineas()).toEqual([['Papa amarilla', { gramos }]]);
    expect(hayHoja()).toBe(0);
  });

  it('«Quitar» quita esa línea y cierra la tarjeta, no la otra pesada', async () => {
    await escaner();
    await escanear(PAPA_P);
    await elegir(soles('S/ 1'));
    await guardar();
    await delante(QUESO_P.codigo, 100);
    await avanzar(300);
    await elegir(soles('S/ 5'));
    await guardar();
    await escanear(PAPA_P);
    await elegir(soles('S/ 2'));
    await guardar();
    await pulsar(QUITAR);
    expect(lineas()).toEqual([
      ['Papa amarilla', { monto: 100 }],
      ['Queso fresco', { monto: 500 }],
    ]);
    expect(botones(VERDE)).toEqual([]);
    expect(leido()).not.toContain('Va S/');
    expect(botones(QUITAR)).toEqual([]);
  });

  it('tocar la tarjeta abre el producto', async () => {
    const app = await escaner();
    await escanear(PAPA_P);
    await elegir(soles('S/ 2'));
    await guardar();
    await pulsar(VERDE);
    expect(app.getPathname()).toBe(`/producto/${PAPA_P.id}`);
  });

  it('CA-20 · el aviso de stock va debajo y suma las dos pesadas', async () => {
    await escaner();
    await venderDeTodo(['antes', PAPA_P, por(700)]);
    await escanear(PAPA_P);
    await porPeso();
    await teclear(PESO, '0.6');
    await guardar();
    await seLee('La app dice que quedan 2.5 kg. Puedes venderlo igual.');
  });

  it('cerrada sin agregar, la pantalla queda como estaba', async () => {
    await escaner();
    await escanear(LECHE);
    await seLee('Van 1');
    await escanear(PAPA_P);
    await elegir(soles('S/ 2'));
    await cerrarHoja();
    expect(hayHoja()).toBe(0);
    await seLee('Van 1', '1 × S/ 4.50');
    expect(botones(/^Leche Gloria 400 g, S\/\s4\.50 · /)).toHaveLength(1);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    expect(camaraEncendida()).toBe(true);
  });

  it('CA-28 · el botón de atrás cierra la hoja y no la pantalla', async () => {
    const atras = botonAtras();
    const app = await escaner();
    await escanear(PAPA_P);
    await atras();
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/escanear');
    expect(camaraEncendida()).toBe(true);
    await tocable('Escribir el número');
  });
});

describe('plan.md · «En esta venta»', () => {
  it('por kilo, su peso y el precio del kilo; «Otro monto», «Sin producto»', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(['a', PAPA_P, por(200)], ['b', 305]);
    await irAEscanear();
    await seLee(
      'En esta venta',
      '2 productos',
      'Otro monto',
      'Sin producto',
      'S/ 3.05',
      'Papa amarilla',
      '0.571 kg · S/ 3.50 el kilo',
      'S/ 2.00',
    );
    await boton(/^Ver venta · S\/\s5\.05$/);
  });
});

describe('CA-26 · la cámara lee sin parar', () => {
  async function conHojaAbierta() {
    await escaner();
    await delante(PAPA_P.codigo, 500);
    await casilla(MONTO);
    await teclear(MONTO, '7');
  }

  it('con la hoja abierta nada entra ni abre otra hoja', async () => {
    const vibro = vibraciones();
    await conHojaAbierta();
    vibro();
    for (const codigo of [PAPA_P.codigo, LECHE.codigo, QUESO_P.codigo, '7750182002837']) {
      await delante(codigo, 2000);
    }
    expect(lineas()).toEqual([]);
    expect(hayHoja()).toBe(1);
    await seLee('Papa amarilla', 'Pesa 2 kg');
    expect(leido()).not.toMatch(/Queso fresco|No está en tus productos|Van /);
    expect(await escritoEn(MONTO)).toBe('7');
    expect(vibro()).toEqual([]);
    expect(camaraEncendida()).toBe(true);
  });

  it.each([
    ['la «X»', () => cerrarHoja()],
    ['tocar fuera', () => tocarFuera()],
  ])('al cerrar con %s y la etiqueta delante, no se abre hasta retirarla 1 segundo', async (_, cerrar) => {
    const vibro = vibraciones();
    await conHojaAbierta();
    await delante(PAPA_P.codigo, 2000);
    await cerrar();
    vibro();
    await delante(PAPA_P.codigo, 3000);
    expect(hayHoja()).toBe(0);
    // Con menos de 1 segundo, tampoco.
    await avanzar(800);
    await enfocar(PAPA_P.codigo);
    await avanzar(300);
    expect(hayHoja()).toBe(0);
    expect(vibro()).toEqual([]);
    await avanzar(1100);
    await enfocar(PAPA_P.codigo);
    await avanzar(300);
    expect(hayHoja()).toBe(1);
    expect(await escritoEn(MONTO)).toBe('');
    expect(vibro()).toEqual(['entró']);
  });

  it('también después de agregar', async () => {
    await conHojaAbierta();
    await guardar();
    await delante(PAPA_P.codigo, 3000);
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { monto: 700 }]]);
    await avanzar(1100);
    await enfocar(PAPA_P.codigo);
    await avanzar(300);
    expect(hayHoja()).toBe(1);
  });

  it('lo que se vio con la hoja abierta cuenta como visto: no entra al cerrar', async () => {
    await conHojaAbierta();
    await delante(LECHE.codigo, 1000);
    await cerrarHoja();
    await delante(LECHE.codigo, 1500);
    expect(lineas()).toEqual([]);
    await avanzar(1100);
    await enfocar(LECHE.codigo);
    await avanzar(300);
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
  });

  it('la cámara no se apaga ni se vuelve a dibujar por usar la hoja', async () => {
    await escaner();
    await escanear(LECHE);
    await avanzar(1000);
    const antes = dibujos.camara;
    await escanear(PAPA_P);
    for (const texto of ['1', '12', '12.', '12.5']) {
      await teclear(MONTO, texto);
      expect(camaraEncendida()).toBe(true);
    }
    await elegir(soles('S/ 2'));
    await porPeso();
    await teclear(PESO, '677');
    await elegir(/^677 gramos ·/);
    await elegir(peso('1 kilo'));
    await porMontoLado();
    await delante(QUESO_P.codigo, 1000);
    await guardar();
    expect(camaraEncendida()).toBe(true);
    expect(dibujos.camara - antes).toBe(0);
  });
});

describe('CA-27 · con una venta a medias de hace 3 horas', () => {
  it('escanear la papa muestra la pregunta y no la hoja', async () => {
    await escaner();
    await venderDeTodo(['antes', PAPA_P, por(100)]);
    irA(Date.now() + TRES_HORAS + 1000);
    await escanear(PAPA_P);
    await seLee('Quedó una venta a medias');
    expect(hayHoja()).toBe(0);
    expect(lineas()).toHaveLength(1);
  });

  it('si se cumplen con la hoja abierta, no se agrega y sale la pregunta', async () => {
    await escaner();
    await venderDeTodo(['antes', PAPA_P, por(100)]);
    await escanear(PAPA_P);
    await elegir(soles('S/ 2'));
    irA(Date.now() + TRES_HORAS + 1000);
    await guardar();
    await seLee('Quedó una venta a medias');
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { monto: 100 }]]);
    expect(screen.queryByText(AGREGAR)).toBeNull();
    expect(botones(VER_VENTA).length).toBeLessThanOrEqual(1);
  });
});
