// Ventas por enviar en las demás pantallas (spec 006, CA-26, CA-27 y CA-34; valores.md, «Envío»,
// «Las hojas con ventas por enviar» y «Cambia de la 005»).
import { act, fireEvent, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  escribir,
  llenarIngreso,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { elegir as elegirMotivo, escapar } from '../productos/tests/pantallas';
import {
  botonDeHoja,
  casillaDeCantidad,
  colorDe,
  cuantoEscrito,
  encima,
  enRojo,
  escribirCuanto,
  GRIS,
  seLeen,
} from '../productos/tests/stock';
import { AVISO_DE_VENTA } from '../tests/valores-venta';
import {
  abrirInicio,
  boton,
  botones,
  confirmar,
  cobrando,
  escanear,
  irAEscanear,
  leido,
  pulsar,
  seLee,
  venta,
  vender,
  ventaTrabada,
} from './tests/pantallas';
import { GASEOSA, laVenta, PAN, VELA } from './tests/ventas';
import type { Producto } from '@mi-bodega/cliente';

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

const ESPERA = AVISO_DE_VENTA.correccionEspera;

/** De Inicio al detalle de ese producto. */
async function detalle(p: Producto) {
  await pulsar('Productos');
  await pulsar(new RegExp(escapar(p.nombre)));
  await tocable('Editar producto');
}

async function hoja(p: Producto, abrir: 'Llegó más' | 'Corregir' | 'Contar') {
  await detalle(p);
  await pulsar(abrir);
  await casillaDeCantidad();
  await avanzar(300);
}

async function contar(cuantos: string, motivo = 'Conté y no coincidía') {
  await escribirCuanto(cuantos);
  if (motivo) await elegirMotivo(motivo);
}

async function guardar(ms = 500) {
  await fireEvent.press(await botonDeHoja());
  await avanzar(ms);
}

const correcciones = () => servidor.de('corregir_stock');
const stock = (p: Producto) => servidor.producto(p.id).stock;

describe('CA-27 · el stock que se ve', () => {
  it('baja en todas las pantallas con la venta por enviar', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [PAN, 2]);
    await escribir('Buscar por nombre o código', 'pan');
    await seLee('Quedan 44');
    await escribir('Buscar por nombre o código', '');
    await irAEscanear();
    await escanear(PAN);
    await seLee('S/ 0.30 · quedan 44');
    await pulsar('Volver');
    await pulsar('Productos');
    await seLee('Quedan 44');
    await pulsar(new RegExp(escapar(PAN.nombre)));
    await seLeen('44', 'en stock');
  });
});

describe('CA-27 · «Corregir» con una venta de ese producto por enviar', () => {
  it('no envía nada, lo dice, conserva lo escrito y luego entra la venta primero', async () => {
    await abrirInicio(servidor);
    const id = await ventaTrabada(servidor, [GASEOSA, 2]);
    await hoja(GASEOSA, 'Corregir');
    await contar('40');
    await guardar();
    await seLee(ESPERA);
    expect(correcciones()).toEqual([]);
    expect(await cuantoEscrito()).toBe('40');
    expect(servidor.compras()).toEqual([]);

    servidor.trabadas.delete(id);
    await guardar(1000);
    expect(correcciones()).toHaveLength(1);
    expect(correcciones()[0]!.cuerpo).toMatchObject({ habia: 22, hay: 40 });
    const orden = servidor.pedidos
      .filter((p) => p.operacion === 'vender' || p.operacion === 'corregir_stock')
      .map((p) => p.operacion);
    expect(orden.at(-1)).toBe('corregir_stock');
    expect(orden.at(-2)).toBe('vender');
    expect(stock(GASEOSA)).toBe(40);
    await seLeen('40', 'en stock');
  });

  it('sin internet tampoco envía la corrección', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [GASEOSA, 2]);
    await hoja(GASEOSA, 'Corregir');
    await contar('40');
    servidor.cortado = true;
    await guardar();
    await seLee(ESPERA);
    expect(correcciones()).toEqual([]);
  });

  it('si la venta ya había entrado sin que el celular lo supiera, queda lo contado', async () => {
    await abrirInicio(servidor);
    // Llega al servidor y la respuesta se pierde; los siguientes intentos fallan.
    servidor.responder('vender', 'se_pierde');
    await vender([GASEOSA, 2]);
    await act(() => void laVenta().confirmar({ medio: 'yape_plin' }));
    await avanzar(300);
    const [{ id }] = venta().porEnviar as unknown as [{ id: string }];
    servidor.trabadas.add(id);
    expect(stock(GASEOSA)).toBe(22);
    await hoja(GASEOSA, 'Corregir');
    await contar('15');
    servidor.trabadas.delete(id);
    await guardar(1000);
    // Si la hoja abrió con la venta restada dos veces, el servidor avisa y basta otro toque.
    if (stock(GASEOSA) !== 15) await guardar(1000);
    expect(stock(GASEOSA)).toBe(15);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('espera 3 segundos como máximo a que se envíe', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [GASEOSA, 2]);
    await hoja(GASEOSA, 'Corregir');
    await contar('40');
    servidor.responder('vender', 'colgado');
    await guardar(2500);
    expect(screen.queryByText(ESPERA)).toBeNull();
    await avanzar(800);
    await seLee(ESPERA);
    expect(correcciones()).toEqual([]);
    expect(await cuantoEscrito()).toBe('40');
  });

  it('la venta de otro producto no la detiene', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [PAN, 2]);
    await hoja(GASEOSA, 'Corregir');
    await contar('20');
    await guardar(3500);
    expect(screen.queryByText(ESPERA)).toBeNull();
    expect(correcciones()).toHaveLength(1);
    expect(stock(GASEOSA)).toBe(20);
  });

  it('las no aceptadas no cuentan', async () => {
    await abrirInicio(servidor);
    servidor.responder('vender', {
      status: 422,
      cuerpo: { codigo: 'venta_invalida', mensaje: 'No.' },
    });
    await cobrando([GASEOSA, 2]);
    await confirmar();
    await pulsar('Volver al inicio');
    await hoja(GASEOSA, 'Corregir');
    await contar('20');
    await guardar(1000);
    expect(screen.queryByText(ESPERA)).toBeNull();
    expect(stock(GASEOSA)).toBe(20);
  });

  it('«Contar» uno sin contar también espera', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [VELA, 2]);
    await hoja(VELA, 'Contar');
    await contar('40', '');
    await guardar();
    await seLee(ESPERA);
    expect(correcciones()).toEqual([]);
  });

  it('«Llegó» envía primero lo pendiente y sigue aunque no se pueda, tras 3 segundos como máximo', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [GASEOSA, 2]);
    await hoja(GASEOSA, 'Llegó más');
    await escribirCuanto('10');
    const antes = servidor.de('vender').length;
    servidor.responder('vender', 'colgado');
    await guardar(2500);
    expect(servidor.de('vender').length).toBe(antes + 1);
    expect(servidor.de('recibir_mercaderia_dueno')).toEqual([]);
    await avanzar(1000);
    expect(servidor.de('recibir_mercaderia_dueno')).toHaveLength(1);
    expect(screen.queryByText(ESPERA)).toBeNull();
    expect(stock(GASEOSA)).toBe(34);
  });
});

describe('CA-26 · «Salir» con ventas por enviar', () => {
  const AVISO =
    'Hay ventas que todavía no se enviaron. Si sales, se enviarán solas cuando haya internet. No borres la app. Toca «Salir» otra vez para salir.';

  async function aAjustes() {
    await pulsar('Ajustes');
    await tocable('Salir');
  }

  it('si no se pueden enviar, avisa; al segundo toque sale, y al volver llegan', async () => {
    await abrirInicio(servidor);
    const id = await ventaTrabada(servidor, [GASEOSA, 2]);
    await aAjustes();
    const antes = servidor.de('vender').length;
    await pulsar('Salir');
    await avanzar(3000);
    await seLee(AVISO);
    expect(servidor.de('vender').length).toBeGreaterThan(antes);
    expect(servidor.de('salir')).toEqual([]);
    expect(almacen.has('sesion')).toBe(true);
    await pulsar('Salir');
    await tocable('Empezar');
    expect(servidor.de('salir')).toHaveLength(1);
    expect(servidor.ventas()).toEqual([]);

    servidor.trabadas.delete(id);
    await pulsar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
  });

  it('si se pueden enviar, las envía y sale sin avisar', async () => {
    await abrirInicio(servidor);
    const id = await ventaTrabada(servidor, [GASEOSA, 2]);
    servidor.trabadas.delete(id);
    await aAjustes();
    await pulsar('Salir');
    await avanzar(1000);
    expect(screen.queryByText(AVISO)).toBeNull();
    await tocable('Empezar');
    const orden = servidor.pedidos.map((p) => p.operacion);
    expect(orden.lastIndexOf('vender')).toBeLessThan(orden.indexOf('salir'));
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('CA-15 · «Salir» borra la venta a medias', async () => {
    await abrirInicio(servidor);
    await cobrando([PAN, 1]);
    await pulsar('Volver');
    await pulsar('Volver');
    await aAjustes();
    await pulsar('Salir');
    await tocable('Empezar');
    await pulsar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(1000);
    await tocable('Ajustes');
    expect(botones(/^Ver venta(?!s)/)).toEqual([]);
  });
});

describe('CA-34 · sin contar es «Sin contar», en gris, también en −14', () => {
  const BAJO = { ...VELA, stock: -14 };

  it('en la lista, al buscar y al escanear', async () => {
    await abrirInicio(servidor, [BAJO]);
    await escribir('Buscar por nombre o código', 'vela');
    await seLee('Sin contar');
    expect(leido()).not.toMatch(/faltan?|14/i);
    await escribir('Buscar por nombre o código', '');
    await irAEscanear();
    await escanear(BAJO);
    await seLee('S/ 1.00 · sin contar');
    expect(leido()).not.toMatch(/faltan|14|Puedes venderlo/i);
    await pulsar('Volver');
    await pulsar('Productos');
    await seLee('Sin contar');
    expect(colorDe('Sin contar')).toBe(GRIS);
    expect(enRojo()).toEqual([]);
  });

  it('en el detalle no hay número ni nota, y el botón dice «Contar»', async () => {
    await abrirInicio(servidor, [BAJO]);
    await detalle(BAJO);
    await seLeen('—', 'sin contar');
    await boton('Contar');
    expect(screen.queryByText(/Vendiste más|faltan/)).toBeNull();
    expect(enRojo()).toEqual([]);
  });

  it.each(['Llegó más', 'Contar'] as const)('en la hoja de «%s»', async (abrir) => {
    await abrirInicio(servidor, [BAJO]);
    await hoja(BAJO, abrir);
    expect(encima().getByText('Vela misionera · sin contar')).toBeOnTheScreen();
  });

  it('si al contar alguien vendió, sale solo el mensaje, sin ningún número', async () => {
    await abrirInicio(servidor, [VELA]);
    await hoja(VELA, 'Contar');
    await escribirCuanto('40');
    servidor.otroCelularVende(VELA.id, 2);
    await guardar(1000);
    expect(encima().getByText(new RegExp(escapar(TXT_CAMBIADO)))).toBeOnTheScreen();
    expect(encima().queryByText(/La app (decía|dice)|-2|−2/)).toBeNull();
    expect(encima().getByText('Vela misionera · sin contar')).toBeOnTheScreen();
    expect(await cuantoEscrito()).toBe('40');
  });

  it('después de recibir lo que estaba bajo cero sin contar, quedan los que llegaron', async () => {
    await abrirInicio(servidor, [BAJO]);
    await hoja(BAJO, 'Llegó más');
    await escribirCuanto('50');
    await guardar(1000);
    await seLee('Listo. Ahora hay 50.');
    await seLeen('50', 'en stock');
  });
});

const TXT_CAMBIADO = 'El stock cambió mientras contabas.';
