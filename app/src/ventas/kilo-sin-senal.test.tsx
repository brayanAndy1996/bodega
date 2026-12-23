// Lo que va por kilo sin señal y con ventas por enviar (spec 008, CA-23 y CA-28; plan.md, «Con la
// 007»; spec 007, los 3 días y CA-22).
import { rmSync } from 'node:fs';

import { act, fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  campo,
  escribir,
  escrito,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { elegir as elegirForma, tarjeta } from '../productos/tests/pantallas';
import { carpeta } from '../tests/expo-sqlite';
import { filasDeCola, ventaDeLa008 } from './tests/archivos';
import {
  AGREGAR,
  casilla,
  COBRAR_OTRO,
  guardar,
  hayHoja,
  MONTO,
  OTRO_MONTO,
  PAPA_P,
  pesosQueSeCortan,
  QUESO_P,
  soles,
} from './tests/hojas';
import {
  abrirInicio,
  agregar,
  arrancar,
  boton,
  botones,
  confirmar,
  elegir,
  irAVenta,
  leido,
  lineas,
  pulsar,
  seLee,
  venderDeTodo,
  venta,
  YAPE_PLIN,
} from './tests/pantallas';
import {
  DOS_DIAS,
  HORA,
  LISTA,
  LUNES,
  prepararHistoria,
  sinSenal,
  TEXTO_007 as T,
  vuelveLaSenal,
} from './tests/sin-senal';
import { COMPRA, irA, laVenta, LECHE, pesa, type Pedida, por } from './tests/ventas';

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

const PAPA_3P = { ...PAPA_P, stock: 3000 };
const CON_PAPA = [...LISTA.filter((p) => p.id !== PAPA_P.id), PAPA_3P, QUESO_P];
/** El martes 22 a las 10:42 a. m. en Lima: el día siguiente al último contacto. */
const HOY = Date.parse('2026-12-22T15:42:00Z');

describe('CA-28 · sin internet funciona igual', () => {
  it('por monto, por peso y «Otro monto» entran, se cobran y quedan por enviar', async () => {
    await sinSenal(servidor, HOY, { lista: CON_PAPA });
    await pulsar(agregar('Papa amarilla'));
    await elegir(soles('S/ 2'));
    await seLee('Pesa 0.571 kg');
    expect(leido()).not.toContain('Necesitas internet');
    await guardar();
    await pulsar(agregar('Queso fresco'));
    await elegir(/^Por peso$/);
    await elegir(/^(½ kilo|medio kilo)$/i);
    await guardar();
    await pulsar(OTRO_MONTO);
    await elegir(soles('S/ 3'));
    await guardar();
    await irAVenta();
    await pulsar(/^Cambiar Otro monto(,|$)/);
    await casilla(COBRAR_OTRO);
    await guardar();
    await pulsar('Cobrar');
    await elegir(YAPE_PLIN);
    await confirmar();
    expect(filasDeCola()).toHaveLength(1);
    // 2.00 + 11.00 + 3.00.
    expect(venta().porEnviar.map((v) => v.total)).toEqual([1600]);
  });
});

describe('plan.md · «Ventas por enviar»', () => {
  it('«0.571 kg · Papa amarilla» y «Otro monto», cada línea con su importe', async () => {
    const cola = [ventaDeLa008(1, 1190, COMPRA, { hora: HOY - 60_000 })];
    await sinSenal(servidor, HOY, { lista: CON_PAPA, cola }, '/por-enviar');
    await pulsar(/S\/\s11\.90/);
    await seLee(
      '1 × Leche Gloria 400 g S/ 4.50',
      '0.677 kg · Papa amarilla S/ 2.37',
      '0.571 kg · Papa amarilla S/ 2.00',
      'Otro monto S/ 3.05',
    );
    expect(leido()).not.toMatch(/undefined|NaN|× Papa|× Otro/);
    await seLee('4 productos');
    expect(pesosQueSeCortan()).toEqual([]);
  });
});

describe('CA-23 · el stock que se ve', () => {
  const conDosSoles: { cola: ReturnType<typeof ventaDeLa008>[] } = {
    cola: [ventaDeLa008(1, 500, [['a', PAPA_3P, por(200)], ['o', 300]], { hora: HOY - 60_000 })],
  };

  it('con 3 kilos y «2 soles» por enviar se ve 2.429 kg, y no salta al llegar', async () => {
    await sinSenal(servidor, HOY, { lista: CON_PAPA, ...conDosSoles });
    await pulsar(agregar('Papa amarilla'));
    await seLee('S/ 3.50 el kilo · quedan 2.429 kg');
    expect(pesosQueSeCortan()).toEqual([]);
    await pulsar('Cerrar');
    await vuelveLaSenal(servidor);
    expect(servidor.producto(PAPA_P.id).stock).toBe(2429);
    await pulsar(agregar('Papa amarilla'));
    await seLee('S/ 3.50 el kilo · quedan 2.429 kg');
  });
});

describe('plan.md · cambiar de forma espera a la cola, en los dos sentidos', () => {
  const ESPERA =
    'Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.';
  const guardados = () => servidor.de('guardar_producto_dueno');

  /** Vende eso sin señal y deja la venta sin poder guardarse (503) aunque vuelva. */
  async function trabada(...que: Pedida[]) {
    servidor.cortado = true;
    await venderDeTodo(...que);
    await act(() => void laVenta().confirmar({ medio: 'yape_plin' }));
    await avanzar(300);
    const { id } = venta().porEnviar.at(-1)!;
    servidor.trabadas.add(id);
    servidor.cortado = false;
    return id;
  }

  async function editarPapa() {
    await pulsar('Productos');
    await fireEvent.press(await tarjeta('Papa amarilla'));
    await pulsar('Editar producto');
    await campo('Nombre');
    await avanzar(1000);
  }

  it.each<[string, Pedida]>([
    ['una pesada', ['a', PAPA_3P, pesa(500)]],
    ['un monto', ['a', PAPA_3P, por(200)]],
  ])('de kilo a unidad con %s: espera, y va primero la venta', async (_, pedida) => {
    await abrirInicio(servidor, CON_PAPA);
    const id = await trabada(pedida);
    await editarPapa();
    await elegirForma('Por unidad');
    await escribir('Precio de venta', '1.00');
    await fireEvent.press(await tocable('Guardar producto'));
    await avanzar(500);
    await seLee(ESPERA);
    expect(guardados()).toEqual([]);
    expect(await escrito('Precio de venta')).toBe('1.00');

    servidor.trabadas.delete(id);
    await fireEvent.press(await tocable('Guardar producto'));
    await avanzar(1000);
    expect(guardados()).toHaveLength(1);
    expect(servidor.ventas()[0]!.marcas).toEqual([]);
    expect(servidor.producto(PAPA_P.id).se_vende_por).toBe('unidad');
  });

  it('«Otro monto» por enviar no detiene nada', async () => {
    await abrirInicio(servidor, CON_PAPA);
    await trabada(['o', 100]);
    await editarPapa();
    await elegirForma('Por unidad');
    await escribir('Precio de venta', '1.00');
    await fireEvent.press(await tocable('Guardar producto'));
    await avanzar(4000);
    expect(guardados()).toHaveLength(1);
    expect(screen.queryByText(ESPERA)).toBeNull();
  });

  it('CA-23 · «Corregir» espera también a las pesadas', async () => {
    await abrirInicio(servidor, CON_PAPA);
    const id = await trabada(['a', PAPA_3P, pesa(500)]);
    await pulsar('Productos');
    await fireEvent.press(await tarjeta('Papa amarilla'));
    await pulsar('Corregir');
    await campo('¿Cuánto hay de verdad?');
    await escribir('¿Cuánto hay de verdad?', '2');
    await elegir(/Se malogró/);
    await pulsar(/^Guardar/);
    await avanzar(4000);
    await seLee(ESPERA);
    expect(servidor.de('corregir_stock')).toEqual([]);
    servidor.trabadas.delete(id);
    await pulsar(/^Guardar/);
    await avanzar(4000);
    expect(servidor.de('corregir_stock').length).toBeGreaterThan(0);
  });
});

describe('spec 007 · con los 3 días vencidos la hoja no se abre', () => {
  const A_PUNTO = LUNES + 72 * HORA - 60_000;

  it.each([
    ['la papa', agregar('Papa amarilla')],
    ['«Otro monto»', OTRO_MONTO],
  ])('se cumplen con «Inicio» a la vista y se toca %s', async (_, tocado) => {
    await sinSenal(servidor, A_PUNTO, { lista: CON_PAPA });
    const casillaDeInicio = await boton(tocado);
    irA(LUNES + 72 * HORA + 60_000);
    await fireEvent.press(casillaDeInicio);
    await avanzar(500);
    expect(hayHoja()).toBe(0);
    await seLee(T.tituloDias);
    expect(lineas()).toEqual([]);
  });

  it('se cumplen con la hoja abierta: no se agrega', async () => {
    await sinSenal(servidor, A_PUNTO, { lista: CON_PAPA });
    await pulsar(agregar('Papa amarilla'));
    await elegir(soles('S/ 2'));
    irA(LUNES + 72 * HORA + 60_000);
    await guardar();
    await seLee(T.tituloDias);
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([]);
  });

  it('con una venta a medias se termina: la hoja sí se abre', async () => {
    await sinSenal(servidor, LUNES + 73 * HORA, {
      lista: CON_PAPA,
      aMedias: { cambio: LUNES + 73 * HORA - 60_000, lineas: [[LECHE, 1]] },
    });
    await pulsar(agregar('Papa amarilla'));
    await casilla(MONTO);
    await elegir(soles('S/ 1'));
    await guardar();
    expect(lineas()).toHaveLength(2);
    expect(botones(AGREGAR)).toEqual([]);
  });

  it('antes de vencer, a los 2 días, se abre', async () => {
    await sinSenal(servidor, DOS_DIAS, { lista: CON_PAPA });
    await pulsar(OTRO_MONTO);
    await casilla(COBRAR_OTRO);
  });
});

it('sin la lista guardada y sin señal, «Cambiar» se apaga y la hoja no se abre sola al volver', async () => {
  prepararHistoria(servidor, {
    lista: CON_PAPA,
    aMedias: { cambio: HOY - 60_000, lineas: [['k1', PAPA_3P, pesa(571)]] },
  });
  rmSync(`${carpeta}/catalogo.db`, { force: true });
  servidor.cortado = true;
  await arrancar(HOY, '/venta');
  await seLee('Papa amarilla', 'S/ 2.00');
  const [cambiar] = botones(/^Cambiar Papa amarilla/);
  expect(cambiar).toBeDisabled();
  await fireEvent.press(cambiar!);
  servidor.cortado = false;
  await avanzar(31_000);
  expect(hayHoja()).toBe(0);
  await pulsar(/^Cambiar Papa amarilla/);
  expect(hayHoja()).toBe(1);
});
