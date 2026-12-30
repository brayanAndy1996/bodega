// CA-19, CA-20 y CA-23 (spec 023) · el cliente de la API: `completarCompra` y `anularCompra`. Qué sale, qué se
// entiende y qué no. Nada lanza ni deja ver lo pagado, el proveedor ni quién la anotó.
import { anularCompra, type Compra, completarCompra, verCompras } from '@mi-bodega/cliente';

import {
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
  uuid,
} from '../acceso/tests/apoyo';
import { MENSAJE_GASTO } from '../acceso/tests/gastos';
import { GASEOSA } from '../productos/tests/stock';
import { HOY } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';

const URL_BASE = 'http://servidor.prueba';
const COMPRA = uuid(400_005);
const PROVEEDOR = 'Distribuidora de Zutano';
const DATOS = { pagado: 7319, proveedor: PROVEEDOR };
const LA_DE_MARIA: Compra = {
  id: COMPRA,
  producto_id: GASEOSA.id,
  nombre: GASEOSA.nombre,
  se_vende_por: 'unidad',
  cantidad: 6,
  pagado: null,
  proveedor: null,
  dia: '2026-12-20',
  anoto: 'María',
};

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.productos = [GASEOSA];
  servidor.comprasDelDueno = [LA_DE_MARIA];
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  for (const secreto of ['7319', 'Zutano', 'María']) {
    expect(expuestoEnAlgunLado(secreto)).toEqual([]);
  }
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const completar = (datos: Parameters<typeof completarCompra>[3] = DATOS) =>
  completarCompra(URL_BASE, TOKEN, COMPRA, datos);
const anular = () => anularCompra(URL_BASE, TOKEN, COMPRA);
const FUNCIONES = [
  ['completarCompra', 'completar_compra', completar],
  ['anularCompra', 'anular_compra', anular],
] as const;

const pedidos = () =>
  servidor.pedidos.map(({ metodo, url, autorizacion, cuerpo }) => {
    expect(autorizacion).toBe(`Bearer ${TOKEN}`);
    return [metodo, url.replace(URL_BASE, ''), cuerpo];
  });

describe('lo que sale y lo que se entrega', () => {
  it('completarCompra: la compra entera; repetida lo dice y no cambia nada', async () => {
    const completa = { ...LA_DE_MARIA, ...DATOS };
    const primera = await completar();
    expect(primera).toEqual({ estado: 'listo', datos: completa });
    await expect(completar()).resolves.toEqual({
      estado: 'listo', datos: completa, repetido: true,
    });
    const uno = ['PUT', `/v1/dueno/compras/${COMPRA}/pagado`, DATOS];
    expect(pedidos()).toEqual([uno, uno]);
  });

  it('completarCompra: sin proveedor no lo inventa', async () => {
    await expect(completar({ pagado: 1500 })).resolves.toMatchObject({
      estado: 'listo', datos: { pagado: 1500, proveedor: null, anoto: 'María' },
    });
    expect(pedidos()[0]![2]).toEqual({ pagado: 1500 });
  });

  it('anularCompra: con un cuerpo vacío, el producto como quedó y si se restó; repetida, igual', async () => {
    const quedo = { producto: { ...GASEOSA, stock: 18, version: GASEOSA.version + 1 }, resto: true };
    await expect(anular()).resolves.toEqual({ estado: 'listo', datos: quedo });
    await expect(anular()).resolves.toEqual({ estado: 'listo', datos: quedo, repetido: true });
    const uno = ['PUT', `/v1/dueno/compras/${COMPRA}/anulacion`, {}];
    expect(pedidos()).toEqual([uno, uno]);
  });

  it('anularCompra: si lo contaron después, `resto` es falso y el stock es el de siempre', async () => {
    servidor.contadosDespues.add(GASEOSA.id);
    await expect(anular()).resolves.toEqual({
      estado: 'listo', datos: { producto: GASEOSA, resto: false },
    });
  });

  it('verCompras: trae quién la anotó, y vacío es el dueño', async () => {
    const sinNombre: Compra = { ...LA_DE_MARIA, id: uuid(400_006), anoto: null };
    servidor.comprasDelDueno = [LA_DE_MARIA, sinNombre];
    await expect(verCompras(URL_BASE, TOKEN)).resolves.toMatchObject({
      estado: 'listo', datos: { compras: [LA_DE_MARIA, sinNombre] },
    });
  });
});

describe('lo que no sale bien', () => {
  it.each(FUNCIONES)('%s: 404, con el mensaje del servidor', async (_, __, llamar) => {
    servidor.comprasDelDueno = [];
    await expect(llamar()).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'compra_no_existe', mensaje: MENSAJE_GASTO.compraNoExiste,
    });
  });

  it('completarCompra: 409 si ya decía otra cosa, y 409 si está anulada', async () => {
    await completar();
    // Con el mismo monto y sin decir a quién, también es otra cosa.
    await expect(completar({ pagado: DATOS.pagado })).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'compra_ya_completada',
    });
    await expect(completar({ pagado: 1 })).resolves.toMatchObject({
      estado: 'rechazado',
      codigo: 'compra_ya_completada',
      mensaje: MENSAJE_GASTO.compraYaCompletada,
    });
    await anular();
    await expect(completar()).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'compra_anulada', mensaje: MENSAJE_GASTO.compraAnulada,
    });
  });

  it.each(FUNCIONES)('%s: 403 a quien no es el dueño, y 403 en «Solo ver»', async (_, __, llamar) => {
    servidor.esVendedor = true;
    await expect(llamar()).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'solo_dueno', mensaje: MENSAJE.soloDueno,
    });
    servidor.esVendedor = false;
    servidor.soloVer = true;
    await expect(llamar()).resolves.toMatchObject({ estado: 'rechazado', codigo: 'solo_ver' });
  });

  it.each(FUNCIONES)('%s: sin conexión, y con la respuesta perdida, se puede repetir', async (_, operacion, llamar) => {
    servidor.responder(operacion, 'sin_conexion', 'se_pierde');
    await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    await expect(llamar()).resolves.toMatchObject({ estado: 'listo', repetido: true });
  });

  it.each(FUNCIONES)('%s espera 10 segundos y no más', async (_, operacion, llamar) => {
    servidor.responder(operacion, 'colgado');
    let quedo: unknown = 'esperando';
    void llamar().then((r) => (quedo = r));
    await jest.advanceTimersByTimeAsync(9_999);
    expect(quedo).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(quedo).toEqual({ estado: 'sin_conexion' });
  });

  // Un 2xx que no se entiende no se toma por bueno: no se sabe si entró.
  it.each<[string, (typeof FUNCIONES)[number][1], () => Promise<unknown>, Respuesta]>([
    ['otra compra', 'completar_compra', completar, { status: 201, cuerpo: { ...LA_DE_MARIA, ...DATOS, id: uuid(1) } }],
    ['una compra sin su día', 'completar_compra', completar, { status: 201, cuerpo: { ...LA_DE_MARIA, dia: undefined } }],
    ['`anoto` que no es un texto', 'completar_compra', completar, { status: 201, cuerpo: { ...LA_DE_MARIA, anoto: 5 } }],
    ['sin `resto`', 'anular_compra', anular, { status: 201, cuerpo: { producto: GASEOSA } }],
    ['sin producto', 'anular_compra', anular, { status: 201, cuerpo: { resto: true } }],
    ['algo que no es JSON', 'anular_compra', anular, { status: 200, texto: '<html>' }],
  ])('no entiende %s', async (_, operacion, llamar, respuesta) => {
    servidor.responder(operacion, respuesta);
    await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});
