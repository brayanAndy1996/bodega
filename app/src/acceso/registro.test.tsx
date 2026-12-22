// Registro: CA-12 y CA-14.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  demora,
  error,
  escrito,
  expuestoEnAlgunLado,
  irARegistro,
  LECHE,
  llenarRegistro,
  MENSAJE,
  prepararCelular,
  REGISTRO,
  sesionGuardada,
  tocable,
  tocar,
  TOKEN,
  UUID,
  uuid,
  type Respuesta,
  irALaLista,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const crear = () => tocar('Crear mi bodega');
const idDe = (ruta: string) => ruta.replace('/v1/bodegas/', '');
const registros = () => servidor.de('registrar_bodega');

async function verSoloLaLeche() {
  await irALaLista();
  expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
  expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
  expect(screen.getByText('Bodega inventada')).toBeOnTheScreen();
  expect(screen.getAllByText('Leche inventada')).toHaveLength(1);
  expect(screen.getByText('Sin contar')).toBeOnTheScreen();
  expect(screen.getByText('S/ 4.50')).toBeOnTheScreen();
  expect(screen.getAllByText(/S\/ /)).toHaveLength(1);
  expect(screen.queryByText('Todavía no tienes productos.')).toBeNull();
}

describe('CA-12 · la lista tras registrarse', () => {
  it('envía el registro, guarda la sesión y muestra solo la leche inventada', async () => {
    await irARegistro();
    await llenarRegistro();
    await crear();
    await verSoloLaLeche();

    expect(registros()).toHaveLength(1);
    const [pedido] = registros();
    const bodegaId = idDe(pedido!.ruta);
    const dispositivo = almacen.get('dispositivo');
    expect(bodegaId).toMatch(UUID);
    expect(dispositivo).toMatch(UUID);
    expect(bodegaId).not.toBe(dispositivo);
    expect(pedido).toMatchObject({
      metodo: 'PUT',
      ruta: `/v1/bodegas/${bodegaId}`,
      autorizacion: null,
    });
    expect(pedido!.cuerpo).toStrictEqual({ ...REGISTRO, dispositivo });
    expect(sesionGuardada()).toStrictEqual({
      token: TOKEN,
      bodega: { id: bodegaId, nombre: 'Bodega inventada' },
    });
    expect(servidor.de('listar_productos')[0]).toMatchObject({
      metodo: 'GET',
      ruta: '/v1/productos',
      autorizacion: `Bearer ${TOKEN}`,
    });
    // Ni el PIN se guarda en el celular ni queda a la vista.
    expect([...almacen.values()].join()).not.toContain(REGISTRO.pin);
    expect(expuestoEnAlgunLado(REGISTRO.pin)).toEqual([]);
  });

  it('tras repetir el registro (se perdió la respuesta) sigue habiendo una sola leche', async () => {
    servidor.responder('registrar_bodega', 'sin_conexion');
    await irARegistro();
    await llenarRegistro();
    await crear();
    await screen.findByText(MENSAJE.sinConexion);
    servidor.responder('registrar_bodega', {
      status: 200,
      cuerpo: { token: TOKEN, bodega: { id: uuid(1), nombre: 'Bodega inventada' } },
    });
    await crear();
    await verSoloLaLeche();
    expect(registros()).toHaveLength(2);
  });

  it('sin productos dice «Todavía no tienes productos.»', async () => {
    servidor.productos = [];
    await irARegistro();
    await llenarRegistro();
    await crear();
    expect(await screen.findByText('Todavía no tienes productos.')).toBeOnTheScreen();
    expect(screen.queryByText(/S\/ /)).toBeNull();
  });

  it('escribe los precios como «S/ 0.05» y dice el stock en kilos o en unidades', async () => {
    const producto = (n: number, se_vende_por: string, precio: number, stock: number) => ({
      ...LECHE,
      id: uuid(600000 + n),
      nombre: `Producto inventado ${n}`,
      se_vende_por,
      precio,
      stock,
      contado: true,
    });
    servidor.productos = [
      producto(1, 'kilo', 350, 2500),
      producto(2, 'unidad', 5, 2500),
      producto(3, 'unidad', 100, 1),
      producto(4, 'unidad', 1230, 0),
    ];
    await irARegistro();
    await llenarRegistro();
    await crear();
    await irALaLista();
    for (const precio of ['S/ 3.50', 'S/ 0.05', 'S/ 1.00', 'S/ 12.30']) {
      expect(await screen.findByText(precio)).toBeOnTheScreen();
    }
    for (const stock of ['Quedan 2.5 kg', 'Quedan 2500', 'Queda 1', 'Agotado']) {
      expect(screen.getAllByText(stock)).toHaveLength(1);
    }
  });
});

describe('CA-14 · antes de enviar', () => {
  it('con los PIN distintos no envía nada y lo dice sin mostrar el PIN', async () => {
    await irARegistro();
    await llenarRegistro({ ...REGISTRO, repetido: '480217' });
    await crear();
    expect(await screen.findByText(MENSAJE.pinDistintos)).toBeOnTheScreen();
    await avanzar(1000);
    expect(servidor.pedidos).toEqual([]);
    expect(sesionGuardada()).toBeUndefined();
    expect(expuestoEnAlgunLado('480216')).toEqual([]);
    expect(expuestoEnAlgunLado('480217')).toEqual([]);
  });

  it.each([
    ['el nombre vacío', { ...REGISTRO, nombre: '' }],
    ['el celular vacío', { ...REGISTRO, celular: '' }],
    ['sin PIN', { ...REGISTRO, pin: '' }],
    ['un PIN de 5 números', { ...REGISTRO, pin: '48021' }],
  ])('con %s no envía nada (la app revisa que esté completo)', async (_, datos) => {
    await irARegistro();
    await llenarRegistro(datos);
    await fireEvent.press(await tocable('Crear mi bodega'));
    await avanzar(1000);
    expect(servidor.pedidos).toEqual([]);
    // Al completar, el mismo botón sí envía.
    await llenarRegistro();
    await crear();
    await irALaLista();
    await screen.findByText('Leche inventada');
    expect(registros()).toHaveLength(1);
  });

  it('tocar dos veces «Crear mi bodega» envía un solo pedido', async () => {
    const soltar = servidor.retener('registrar_bodega');
    await irARegistro();
    await llenarRegistro();
    const boton = await tocable('Crear mi bodega');
    demora.ms = 200; // el almacén del celular todavía no contesta al segundo toque
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(1000);
    expect(registros()).toHaveLength(1);
    // Con el pedido ya en camino tampoco sale otro.
    await fireEvent.press(boton);
    await avanzar(1000);
    expect(registros()).toHaveLength(1);
    soltar({ status: 201, cuerpo: { token: TOKEN, bodega: { id: uuid(1), nombre: 'Bodega inventada' } } });
    await avanzar(1000);
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(registros()).toHaveLength(1);
  });
});

describe('CA-14 · mala señal y reintento', () => {
  async function fallarUnaVez(respuesta: Respuesta, mensaje: string) {
    servidor.responder('registrar_bodega', respuesta);
    await irARegistro();
    await llenarRegistro();
    await crear();
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
  }

  async function verLoEscrito() {
    expect(await escrito('Nombre de tu bodega')).toBe(REGISTRO.nombre);
    expect(await escrito('Tu celular')).toBe(REGISTRO.celular);
    expect(await escrito('Crea un PIN de 6 números')).toBe(REGISTRO.pin);
    expect(await escrito('Repite el PIN')).toBe(REGISTRO.pin);
  }

  it.each<[string, Respuesta, string]>([
    ['sin conexión', 'sin_conexion', MENSAJE.sinConexion],
    ['una respuesta que no cumple el contrato', { status: 200, texto: '<html></html>' }, MENSAJE.sinConexion],
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('tras %s conserva lo escrito y reintenta con el mismo identificador', async (_, respuesta, mensaje) => {
    await fallarUnaVez(respuesta, mensaje);
    await verLoEscrito();
    expect(sesionGuardada()).toBeUndefined();
    expect(expuestoEnAlgunLado(REGISTRO.pin)).toEqual([]);
    await crear();
    await irALaLista();
    await screen.findByText('Leche inventada');
    const [primero, segundo] = registros();
    expect(registros()).toHaveLength(2);
    expect(segundo!.ruta).toBe(primero!.ruta);
    expect(segundo!.cuerpo).toStrictEqual(primero!.cuerpo);
  });

  it('espera 10 segundos antes de decir que no hay conexión, y reintenta igual', async () => {
    servidor.responder('registrar_bodega', 'colgado');
    await irARegistro();
    await llenarRegistro();
    await crear();
    await avanzar(9000);
    expect(screen.queryByText(MENSAJE.sinConexion)).toBeNull();
    await avanzar(1500);
    expect(screen.getByText(MENSAJE.sinConexion)).toBeOnTheScreen();
    await verLoEscrito();
    await crear();
    await irALaLista();
    await screen.findByText('Leche inventada');
    expect(registros()).toHaveLength(2);
    expect(registros()[1]!.ruta).toBe(registros()[0]!.ruta);
  });

  it.each([
    ['el nombre', { ...REGISTRO, nombre: 'Bodega inventada 2' }],
    ['el celular', { ...REGISTRO, celular: '900480318' }],
    ['el PIN', { ...REGISTRO, pin: '135790' }],
  ])('si cambió %s, reintenta con un identificador de bodega nuevo', async (_, nuevos) => {
    await fallarUnaVez('sin_conexion', MENSAJE.sinConexion);
    await llenarRegistro(nuevos);
    await crear();
    await irALaLista();
    await screen.findByText('Leche inventada');
    const [primero, segundo] = registros();
    expect(registros()).toHaveLength(2);
    expect(idDe(segundo!.ruta)).toMatch(UUID);
    expect(segundo!.ruta).not.toBe(primero!.ruta);
    // El celular físico sigue siendo el mismo.
    expect(segundo!.cuerpo).toStrictEqual({ ...nuevos, dispositivo: primero!.cuerpo!.dispositivo });
  });
});

describe('CA-14 · el servidor rechaza el registro', () => {
  it.each([
    [409, 'celular_registrado', MENSAJE.celularRegistrado, REGISTRO.pin],
    [422, 'pin_facil', MENSAJE.pinFacil, '121212'],
    [422, 'celular_invalido', MENSAJE.celularInvalido, REGISTRO.pin],
  ])('%i %s: muestra su mensaje tal cual, sin el PIN, y no entra', async (status, codigo, mensaje, pin) => {
    servidor.responder('registrar_bodega', error(status, codigo, mensaje));
    await irARegistro();
    await llenarRegistro({ ...REGISTRO, pin });
    await crear();
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
    expect(screen.getByText('Crea tu bodega')).toBeOnTheScreen();
    expect(await escrito('Nombre de tu bodega')).toBe(REGISTRO.nombre);
    expect(await escrito('Tu celular')).toBe(REGISTRO.celular);
    expect(sesionGuardada()).toBeUndefined();
    expect(expuestoEnAlgunLado(pin)).toEqual([]);
  });
});
