// CA-15 y CA-16 (spec 023) · el cliente de la API: las cuatro llamadas de vendedores, la llegada que anota un
// vendedor y «Salir» con `todas`. Qué sale, qué se entiende y qué no; nada lanza ni deja ver el PIN ni el código.
import {
  agregarVendedor,
  anotarLlegada,
  darCodigoAVendedor,
  ingresar,
  quitarVendedor,
  salir,
  verCelulares,
  verVendedores,
} from '@mi-bodega/cliente';

import {
  BODEGA,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  LECHE,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
  uuid,
} from '../acceso/tests/apoyo';
import { ESTE, REDMI } from '../acceso/tests/celulares';
import { EL_28, idDeVendedor, MARIA, MAXIMILIANO, ROSA } from '../acceso/tests/vendedores';
import { irA } from '../ventas/tests/ventas';
import { CODIGO, PIN } from './tests/apoyo';

const URL_BASE = 'http://servidor.prueba';
const NUEVO = idDeVendedor(9);
const LLEGADA = uuid(31);
const DATOS = { nombre: 'Ana', celular: '900 000 009', pin: PIN };
const LLEGA = { producto_id: LECHE.id, se_vende_por: 'unidad' as const, cantidad: 10 };

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
  servidor.vendedores = [ROSA, MAXIMILIANO, MARIA];
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect([...expuestoEnAlgunLado(PIN), ...expuestoEnAlgunLado(CODIGO)]).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => verVendedores(URL_BASE, TOKEN);
const agregar = () => agregarVendedor(URL_BASE, TOKEN, NUEVO, DATOS);
const dar = (id = MARIA.id) => darCodigoAVendedor(URL_BASE, TOKEN, id, { pin: PIN });
const quitar = (id = MARIA.id) => quitarVendedor(URL_BASE, TOKEN, id);
const llega = () => anotarLlegada(URL_BASE, TOKEN, LLEGADA, LLEGA);

const FUNCIONES = [
  ['verVendedores', 'ver_vendedores', ver],
  ['agregarVendedor', 'agregar_vendedor', agregar],
  ['darCodigoAVendedor', 'dar_codigo_a_vendedor', dar],
  ['quitarVendedor', 'quitar_vendedor', quitar],
  ['anotarLlegada', 'recibir_mercaderia', llega],
] as const;

/** El único pedido que salió. */
function elPedido() {
  expect(servidor.pedidos).toHaveLength(1);
  const { metodo, url, autorizacion, cuerpo } = servidor.pedidos[0]!;
  expect(autorizacion).toBe(`Bearer ${TOKEN}`);
  return [metodo, url.replace(URL_BASE, ''), cuerpo];
}

describe('lo que sale y lo que se entrega', () => {
  it('verVendedores: la lista en su orden, con su tope', async () => {
    await expect(ver()).resolves.toEqual({
      estado: 'listo',
      datos: { vendedores: [MARIA, MAXIMILIANO, ROSA], tope: 10 },
    });
    expect(elPedido()).toEqual(['GET', '/v1/dueno/vendedores', null]);
  });

  it('agregarVendedor: con el `id` del celular, y trae su código', async () => {
    const ana = {
      id: NUEVO, nombre: 'Ana', celular: '900000009', estado: 'por_entrar', codigo_vence: EL_28 + 86_400_000, usado: null,
    };
    await expect(agregar()).resolves.toEqual({
      estado: 'listo',
      datos: { vendedor: ana, codigo: CODIGO, vence: EL_28 + 86_400_000 },
    });
    expect(elPedido()).toEqual(['PUT', `/v1/dueno/vendedores/${NUEVO}`, DATOS]);
  });

  it('darCodigoAVendedor: solo con el PIN', async () => {
    await expect(dar()).resolves.toMatchObject({
      estado: 'listo',
      datos: { vendedor: { id: MARIA.id, estado: 'con_acceso' }, codigo: CODIGO },
    });
    expect(elPedido()).toEqual([
      'POST', `/v1/dueno/vendedores/${MARIA.id}/codigos-de-pin`, { pin: PIN },
    ]);
  });

  it('quitarVendedor: sin cuerpo; repetirlo sale igual', async () => {
    const quedo = { estado: 'listo', datos: { ...MARIA, estado: 'sin_acceso' } };
    await expect(quitar()).resolves.toEqual(quedo);
    expect(elPedido()).toEqual(['DELETE', `/v1/dueno/vendedores/${MARIA.id}`, null]);
    await expect(quitar()).resolves.toEqual(quedo);
  });

  it('anotarLlegada: por la ruta de todos, sin nada del costo; repetida lo dice y no suma otra vez', async () => {
    const quedo = { id: LECHE.id, stock: 10 };
    const primera = await llega();
    expect(primera).toMatchObject({ estado: 'listo', datos: quedo });
    expect(primera).not.toHaveProperty('repetido');
    expect(elPedido()).toEqual(['PUT', `/v1/llegadas/${LLEGADA}`, LLEGA]);
    await expect(llega()).resolves.toMatchObject({ estado: 'listo', datos: quedo, repetido: true });
    expect(servidor.delDueno()).toEqual([]);
  });

  it('anotarLlegada: el 409 trae el producto como está ahora', async () => {
    const ahora = { ...LECHE, se_vende_por: 'kilo' as const };
    servidor.responder('recibir_mercaderia', {
      status: 409,
      cuerpo: { codigo: 'forma_cambiada', mensaje: MENSAJE.formaCambiada, producto: ahora },
    });
    await expect(llega()).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'forma_cambiada', producto: ahora,
    });
  });

  it.each([
    [undefined, null],
    [false, null],
    [true, 'si'],
  ])('salir con `todas` en %s', async (todas, va) => {
    await expect(salir(URL_BASE, TOKEN, todas)).resolves.toEqual({ estado: 'listo', datos: null });
    expect(new URL(servidor.pedidos[0]!.url).searchParams.get('todas')).toBe(va);
  });
});

describe('lo que dice de más o de menos', () => {
  it('un vendedor sin `codigo_vence` ni `usado` sirve igual', async () => {
    const { id, nombre, celular, estado } = MARIA;
    const cuerpo = { vendedores: [{ id, nombre, celular, estado }], tope: 10 };
    servidor.responder('ver_vendedores', { status: 200, cuerpo });
    await expect(ver()).resolves.toEqual({ estado: 'listo', datos: cuerpo });
  });

  it.each([[{ ...REDMI, persona: 'María' }], [{ ...REDMI, persona: null }], [REDMI]])(
    'un celular con su persona, vacía o sin venir',
    async (celular) => {
      servidor.celulares = [ESTE, celular];
      await expect(verCelulares(URL_BASE, TOKEN)).resolves.toMatchObject({
        estado: 'listo',
        datos: { celulares: [ESTE, celular] },
      });
    },
  );

  // Un servidor que todavía no se actualizó, o uno de después: se entra igual.
  it.each([
    ['vendedor', { rol: 'vendedor' }],
    ['dueño', { rol: 'dueno' }],
    ['sin decirlo', {}],
  ])('al entrar, el `rol` llega como lo dijo el servidor: %s', async (_, conRol) => {
    servidor.responder('ingresar', { status: 201, cuerpo: { token: TOKEN, bodega: BODEGA, ...conRol } });
    const ingreso = { celular: '900000002', pin: '135790', dispositivo: DISPOSITIVO };
    await expect(ingresar(URL_BASE, ingreso)).resolves.toEqual({
      estado: 'listo',
      datos: { token: TOKEN, bodega: BODEGA, ...conRol },
    });
  });
});

describe.each(FUNCIONES)('%s cuando no sale bien', (_, operacion, llamar) => {
  it('cada rechazo trae su código y su mensaje', async () => {
    const rechazos: [number, string, string][] = [
      [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [403, 'pin_actual_errado', MENSAJE.pinActualErrado],
      [404, 'vendedor_no_existe', MENSAJE.vendedorNoExiste],
      [409, 'vendedor_ya_guardado', MENSAJE.vendedorYaGuardado],
      [409, 'plan_sin_vendedores', MENSAJE.planSinVendedores],
      [409, 'tope_de_vendedores', MENSAJE.topeDeVendedores],
      [409, 'numero_de_otra_cuenta', MENSAJE.numeroDeOtraCuenta],
      [422, 'nombre_de_vendedor_invalido', MENSAJE.nombreDeVendedorInvalido],
      [503, 'no_disponible', MENSAJE.noDisponible],
    ];
    for (const [status, codigo, mensaje] of rechazos) {
      servidor.responder(operacion, error(status, codigo, mensaje));
      await expect(llamar()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
    }
  });

  it('un 429 trae cuánto esperar', async () => {
    servidor.responder(operacion, error(429, 'demasiados_intentos', MENSAJE.demasiados, 900));
    await expect(llamar()).resolves.toMatchObject({
      estado: 'rechazado', codigo: 'demasiados_intentos', esperaSegundos: 900,
    });
  });

  it.each<[string, Respuesta]>([
    ['una página web', { status: 200, texto: '<html></html>' }],
    ['un cuerpo vacío', { status: 200, cuerpo: {} }],
    ['`null`', { status: 200, cuerpo: null }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['sin red', 'sin_conexion'],
  ])('%s: sin conexión, y no lanza', async (__, respuesta) => {
    servidor.responder(operacion, respuesta);
    await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  });

  it('espera 10 segundos y no más', async () => {
    servidor.responder(operacion, 'colgado');
    let quedo: unknown = 'esperando';
    void llamar().then((r) => (quedo = r));
    await jest.advanceTimersByTimeAsync(9_999);
    expect(quedo).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(quedo).toEqual({ estado: 'sin_conexion' });
  });
});

describe('una respuesta que no cumple el contrato no se cree', () => {
  const lista = (cambios: object) => ({ vendedores: [{ ...MARIA, ...cambios }], tope: 10 });
  it.each<[string, unknown]>([
    ['sin tope', { vendedores: [MARIA] }],
    ['un vendedor sin `id`', lista({ id: 7 })],
    ['sin nombre', lista({ nombre: null })],
    ['sin celular', lista({ celular: undefined })],
    ['un estado que no es texto', lista({ estado: 3 })],
    ['una hora en texto', lista({ usado: 'ayer' })],
    ['un vencimiento en texto', lista({ codigo_vence: 'mañana' })],
  ])('la lista: %s', async (_, cuerpo) => {
    servidor.responder('ver_vendedores', { status: 200, cuerpo });
    await expect(ver()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  const bien = { vendedor: MARIA, codigo: CODIGO, vence: EL_28 };
  it.each<[string, unknown]>([
    ['sin el vendedor', { codigo: CODIGO, vence: EL_28 }],
    ['sin código', { ...bien, codigo: undefined }],
    ['con 11 cifras', { ...bien, codigo: '12345678901' }],
    ['un código que es un número', { ...bien, codigo: 123456789012 }],
    ['sin vencimiento', { ...bien, vence: null }],
  ])('el código: %s', async (_, cuerpo) => {
    for (const [operacion, llamar] of [
      ['agregar_vendedor', agregar],
      ['dar_codigo_a_vendedor', dar],
    ] as const) {
      servidor.responder(operacion, { status: 201, cuerpo });
      await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    }
  });
});
