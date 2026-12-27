// «Otro monto» y su casilla en «Inicio» (spec 008, CA-17 y CA-19; plan.md, «Pantallas»).
import { screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { conEspacioComun, nombresTocables, prepararCelular } from '../acceso/tests/apoyo';
import { ATAJOS_DE_MONTO, AVISO_DE_HOJA } from '../tests/valores-kilo';
import {
  AGREGAR,
  BODEGA_KILO,
  botonAtras,
  casilla,
  cerrarHoja,
  COBRAR_OTRO,
  escritoEn,
  estaMarcado,
  guardar,
  hayCasilla,
  hayHoja,
  hayOpcion,
  MONTO,
  OTRO_MONTO,
  PAPA_P,
  PESO,
  porPeso,
  soles,
  teclear,
  tocarFuera,
} from './tests/hojas';
import {
  abrirInicio,
  agregar,
  BARRA,
  boton,
  botones,
  BOLSA,
  elegir,
  HUEVO,
  leido,
  lineas,
  pulsar,
  seLee,
  venderDeTodo,
  VER_VENTA,
} from './tests/pantallas';
import { GASEOSA, irA, LECHE, por } from './tests/ventas';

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

/** Lo que se toca en Inicio, sin la barra ni lo de arriba. */
const demas = () =>
  nombresTocables()
    .filter((n) => ![...BARRA, 'Ajustes', 'Avisos', 'Buscar por nombre o código'].includes(n))
    .map(conEspacioComun);

describe('CA-17 · «Sin código de barras»', () => {
  it('por kilo y por unidad juntos, por nombre, y «Otro monto» al final', async () => {
    await abrirInicio(servidor, [...BODEGA_KILO, BOLSA]);
    await seLee('Sin código de barras', 'Toca para agregar', 'Otro monto');
    // El precio de lo que va por kilo puede decir «el kilo».
    expect(demas().map((n) => n.replace(/ el kilo$/, ''))).toEqual([
      'Ver ventas',
      'Agregar Azafrán molido, S/ 9000.00',
      'Agregar Bolsa chica, S/ 0.20',
      'Agregar Huevo, S/ 0.70',
      'Agregar Pan francés, S/ 0.30',
      'Agregar Papa amarilla, S/ 3.50',
      'Agregar Queso fresco, S/ 22.00',
      'Agregar otro monto',
    ]);
  });

  it('uno por kilo con código de fábrica no sale ahí', async () => {
    await abrirInicio(servidor, [{ ...PAPA_P, codigo: LECHE.codigo }, HUEVO]);
    expect(demas()).toEqual(['Ver ventas', 'Agregar Huevo, S/ 0.70', 'Agregar otro monto']);
  });

  it('sin ninguno con código de la app, la sección tiene solo esa casilla', async () => {
    await abrirInicio(servidor, [LECHE, GASEOSA]);
    await seLee('Sin código de barras', 'Otro monto');
    expect(demas()).toEqual(['Ver ventas', 'Agregar otro monto']);
  });

  it('sin productos no sale', async () => {
    await abrirInicio(servidor, []);
    expect(botones(OTRO_MONTO)).toEqual([]);
    expect(screen.queryByText('Sin código de barras')).toBeNull();
  });

  it('la casilla lleva borde punteado y «Otro monto»', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    const casillaDeInicio = await boton(OTRO_MONTO);
    const estilos: unknown[] = [];
    const andar = (e: TestInstance) => {
      estilos.push((StyleSheet.flatten(e.props.style as never) ?? {}) as object);
      for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo);
    };
    andar(casillaDeInicio);
    expect(estilos).toContainEqual(expect.objectContaining({ borderStyle: 'dashed' }));
    expect(screen.getByText('Otro monto')).toBeOnTheScreen();
  });

  it('dos pesadas cuentan 2 en la esquina de su casilla', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    for (const texto of ['S/ 1', 'S/ 3']) {
      await pulsar(agregar('Papa amarilla'));
      await elegir(soles(texto));
      await guardar();
    }
    await boton(/^Agregar Papa amarilla, S\/\s3\.50( el kilo)?, van 2$/);
    await boton(/^Ver venta · S\/\s4\.00$/);
  });
});

describe('CA-17 · la hoja «Otro monto»', () => {
  async function abrir() {
    const app = await abrirInicio(servidor, BODEGA_KILO);
    await pulsar(OTRO_MONTO);
    await casilla(COBRAR_OTRO);
    return app;
  }

  it('su texto, la casilla y los cinco atajos; no hay lados', async () => {
    await abrir();
    await seLee(
      'Otro monto',
      'Para cobrar algo que no está en tu lista. No cambia el stock.',
      COBRAR_OTRO,
    );
    await boton('Cerrar');
    for (const [texto] of ATAJOS_DE_MONTO) expect(hayOpcion(soles(texto))).toBe(1);
    expect(hayOpcion(/^Por peso$/)).toBe(0);
    expect(hayOpcion(/^Por monto$/)).toBe(0);
    expect(hayCasilla(MONTO) + hayCasilla(PESO)).toBe(0);
    const { props } = await casilla(COBRAR_OTRO);
    expect(props.autoFocus).toBeFalsy();
    expect(['decimal-pad', 'numeric']).toContain(props.keyboardType);
    expect(await boton(AGREGAR)).toBeEnabled();
    expect(leido()).not.toMatch(/Pesa |kilo ·/);
  });

  it('agrega S/ 2.00 en 3 toques y la línea dice «Otro monto»', async () => {
    const app = await abrirInicio(servidor, BODEGA_KILO);
    await pulsar(OTRO_MONTO);
    await elegir(soles('S/ 2'));
    expect(await estaMarcado(soles('S/ 2'))).toBe(true);
    await guardar();
    expect(lineas()).toEqual([['Otro monto', { monto: 200 }]]);
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/inicio');
    await boton(/^Ver venta · S\/\s2\.00$/);
    await pulsar(VER_VENTA);
    await seLee('Otro monto', 'Sin producto', 'S/ 2.00');
  });

  it('escrito: 3.05 quedan en 305 céntimos', async () => {
    await abrir();
    await teclear(COBRAR_OTRO, '3.05');
    await guardar();
    expect(lineas()).toEqual([['Otro monto', { monto: 305 }]]);
  });

  it.each([
    ['', AVISO_DE_HOJA.otroNada],
    ['0', AVISO_DE_HOJA.otroNada],
    ['1.234', AVISO_DE_HOJA.montoForma],
    ['100000', AVISO_DE_HOJA.montoAlto],
  ])('«%s»: «%s»', async (escrito, aviso) => {
    await abrir();
    await teclear(COBRAR_OTRO, escrito);
    expect(leido()).not.toContain(aviso);
    await guardar();
    await seLee(aviso);
    expect(await escritoEn(COBRAR_OTRO)).toBe(escrito);
    expect(lineas()).toEqual([]);
    expect(hayHoja()).toBe(1);
  });

  it('el aviso se va al volver a escribir', async () => {
    await abrir();
    await guardar();
    await seLee(AVISO_DE_HOJA.otroNada);
    await teclear(COBRAR_OTRO, '1');
    expect(leido()).not.toContain(AVISO_DE_HOJA.otroNada);
  });

  it('con la venta llena, o pasada del tope, lo dice y no agrega', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(...Array.from({ length: 200 }, (_, i): [string, number] => [`p${i}`, 100]));
    await pulsar(OTRO_MONTO);
    await teclear(COBRAR_OTRO, '1');
    await guardar();
    await seLee(AVISO_DE_HOJA.topeLineas);
    expect(lineas()).toHaveLength(200);
  });

  it('pasada de S/ 999999.99 tampoco', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(...Array.from({ length: 10 }, (_, i): [string, number] => [`p${i}`, 9_999_999]));
    await pulsar(OTRO_MONTO);
    await teclear(COBRAR_OTRO, '1');
    await guardar();
    await seLee(AVISO_DE_HOJA.topeTotal);
    expect(lineas()).toHaveLength(10);
  });

  it('CA-27 · si la venta cumple 3 horas con la hoja abierta, sale la pregunta y no se agrega', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await venderDeTodo(['antes', PAPA_P, por(100)]);
    await pulsar(OTRO_MONTO);
    await teclear(COBRAR_OTRO, '1');
    irA(Date.now() + 3 * 3_600_000 + 1000);
    await guardar();
    await seLee('Quedó una venta a medias');
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { monto: 100 }]]);
  });

  it('S/ 99999.99 entra', async () => {
    await abrir();
    await teclear(COBRAR_OTRO, '99999.99');
    await guardar();
    expect(lineas()).toEqual([['Otro monto', { monto: 9_999_999 }]]);
  });

  it.each([
    ['la «X»', () => cerrarHoja()],
    ['tocar fuera', () => tocarFuera()],
  ])('%s: cierra sin agregar', async (_, cerrar) => {
    await abrir();
    await elegir(soles('S/ 5'));
    await cerrar();
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([]);
    await pulsar(OTRO_MONTO);
    expect(await escritoEn(COBRAR_OTRO)).toBe('');
  });

  it('CA-28 · el botón de atrás cierra la hoja', async () => {
    const atras = botonAtras();
    const app = await abrir();
    await atras();
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
  });

  it('el lado «Por peso» de otra hoja no se cuela', async () => {
    await abrirInicio(servidor, BODEGA_KILO);
    await pulsar(agregar('Papa amarilla'));
    await porPeso();
    await cerrarHoja();
    await pulsar(OTRO_MONTO);
    expect(hayCasilla(PESO)).toBe(0);
    await casilla(COBRAR_OTRO);
  });
});
