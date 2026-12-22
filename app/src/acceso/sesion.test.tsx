// Ingreso, sesión guardada y salida: CA-13.
import { fireEvent, renderRouter, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  BODEGA,
  campo,
  demora,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  irAIngreso,
  irARegistro,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  REGISTRO,
  sesionGuardada,
  tocable,
  tocar,
  TOKEN,
  UUID,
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

const verLista = async () => {
  expect(await screen.findByText('Leche de ejemplo')).toBeOnTheScreen();
  expect(screen.getByText('Productos')).toBeOnTheScreen();
  expect(screen.getByText(BODEGA.nombre)).toBeOnTheScreen();
};

const verBienvenida = async () => {
  await tocable('Empezar');
  await tocable('Ya tengo cuenta');
  expect(screen.queryByText('Leche de ejemplo')).toBeNull();
};

const verIngresoConAviso = async () => {
  expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
  expect(screen.getByText('Hola de nuevo')).toBeOnTheScreen();
  await campo('Tu celular');
  await campo('Tu PIN');
  expect(screen.queryByText('Leche de ejemplo')).toBeNull();
};

describe('CA-13 · abrir la app', () => {
  it('sin sesión muestra la bienvenida y no pide nada al servidor', async () => {
    await abrirApp();
    await verBienvenida();
    expect(servidor.pedidos).toEqual([]);
  });

  it('con la sesión guardada entra directo a la lista, con su token', async () => {
    guardarSesion();
    await abrirApp();
    await verLista();
    expect(screen.queryByText('Empezar')).toBeNull();
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      ruta: '/v1/productos',
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it('al cerrarla y abrirla tras registrarse entra directo a la lista', async () => {
    await irARegistro();
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await screen.findByText('Leche de ejemplo');
    await screen.unmount();

    await abrirApp();
    expect(await screen.findByText('Leche de ejemplo')).toBeOnTheScreen();
    expect(screen.getByText(REGISTRO.nombre)).toBeOnTheScreen();
    expect(screen.queryByText('Empezar')).toBeNull();
    expect(servidor.de('registrar_bodega')).toHaveLength(1);
  });

  it.each([
    ['sin conexión', 'sin_conexion' as const, MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s lo dice en la lista y no cierra la sesión', async (_, respuesta, mensaje) => {
    guardarSesion();
    servidor.responder('listar_productos', respuesta);
    await abrirApp();
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
    expect(screen.getByText('Productos')).toBeOnTheScreen();
    expect(screen.queryByText('Todavía no tienes productos.')).toBeNull();
    expect(sesionGuardada()).toStrictEqual({ token: TOKEN, bodega: BODEGA });
  });
});

describe('CA-13 · ingresar', () => {
  it('envía celular, PIN y el dispositivo, guarda la sesión y muestra la lista', async () => {
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();

    const dispositivo = almacen.get('dispositivo');
    expect(dispositivo).toMatch(UUID);
    expect(servidor.de('ingresar')).toHaveLength(1);
    expect(servidor.de('ingresar')[0]).toMatchObject({
      metodo: 'POST',
      ruta: '/v1/sesiones',
      autorizacion: null,
    });
    expect(servidor.de('ingresar')[0]!.cuerpo).toStrictEqual({
      celular: '900480317',
      pin: '480216',
      dispositivo,
    });
    expect(sesionGuardada()).toStrictEqual({ token: OTRO_TOKEN, bodega: BODEGA });
    expect(servidor.de('listar_productos')[0]!.autorizacion).toBe(`Bearer ${OTRO_TOKEN}`);
    expect(expuestoEnAlgunLado('480216')).toEqual([]);
  });

  it('usa el dispositivo ya creado y no lo cambia', async () => {
    almacen.set('dispositivo', DISPOSITIVO);
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();
    expect(servidor.de('ingresar')[0]!.cuerpo!.dispositivo).toBe(DISPOSITIVO);
    expect(almacen.get('dispositivo')).toBe(DISPOSITIVO);
  });

  it('con PIN errado muestra el mensaje del servidor, sin el PIN, y no entra', async () => {
    servidor.responder('ingresar', error(401, 'credenciales_invalidas', MENSAJE.credenciales));
    await irAIngreso();
    await llenarIngreso('900480317', '135790');
    await tocar('Ingresar');
    expect(await screen.findByText(MENSAJE.credenciales)).toBeOnTheScreen();
    expect(screen.getByText('Hola de nuevo')).toBeOnTheScreen();
    expect(sesionGuardada()).toBeUndefined();
    expect(expuestoEnAlgunLado('135790')).toEqual([]);
  });

  it('sin conexión lo dice y al reintentar entra', async () => {
    servidor.responder('ingresar', 'sin_conexion');
    await irAIngreso();
    await llenarIngreso();
    await tocar('Ingresar');
    expect(await screen.findByText(MENSAJE.sinConexion)).toBeOnTheScreen();
    expect(sesionGuardada()).toBeUndefined();
    expect(expuestoEnAlgunLado('480216')).toEqual([]);
    await tocar('Ingresar');
    await verLista();
  });

  it('tocar dos veces «Ingresar» envía un solo pedido', async () => {
    const soltar = servidor.retener('ingresar');
    await irAIngreso();
    await llenarIngreso();
    const boton = await tocable('Ingresar');
    demora.ms = 200;
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(1000);
    expect(servidor.de('ingresar')).toHaveLength(1);
    soltar({ status: 201, cuerpo: { token: OTRO_TOKEN, bodega: BODEGA } });
    await avanzar(1000);
    await verLista();
    expect(servidor.de('ingresar')).toHaveLength(1);
  });

  it.each([
    ['el celular vacío', '', '480216'],
    ['el PIN vacío', '900480317', ''],
  ])('con %s no envía nada', async (_, celular, pin) => {
    await irAIngreso();
    await llenarIngreso(celular, pin);
    await fireEvent.press(await tocable('Ingresar'));
    await avanzar(1000);
    expect(servidor.pedidos).toEqual([]);
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();
  });
});

describe('CA-13 · salir', () => {
  async function entrarALaLista() {
    guardarSesion();
    await abrirApp();
    await verLista();
  }

  it('cierra la sesión en el servidor, la borra y lleva a la bienvenida', async () => {
    await entrarALaLista();
    await tocar('Salir');
    await verBienvenida();
    expect(servidor.de('salir')).toHaveLength(1);
    expect(servidor.de('salir')[0]).toMatchObject({
      metodo: 'DELETE',
      ruta: '/v1/sesiones/actual',
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
    expect(almacen.has('sesion')).toBe(false);
    expect(almacen.get('dispositivo')).toBe(DISPOSITIVO);

    await screen.unmount();
    await abrirApp();
    await verBienvenida();
  });

  it('después de salir se puede volver a ingresar con el mismo dispositivo', async () => {
    await entrarALaLista();
    await tocar('Salir');
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();
    expect(servidor.de('ingresar')[0]!.cuerpo!.dispositivo).toBe(DISPOSITIVO);
    expect(servidor.de('listar_productos').at(-1)!.autorizacion).toBe(`Bearer ${OTRO_TOKEN}`);
  });

  it('tocar dos veces «Salir» envía un solo pedido', async () => {
    const soltar = servidor.retener('salir');
    await entrarALaLista();
    const boton = await tocable('Salir');
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(500);
    expect(servidor.de('salir')).toHaveLength(1);
    soltar({ status: 204 });
    await verBienvenida();
    expect(servidor.de('salir')).toHaveLength(1);
  });

  it.each([
    ['sin conexión', 'sin_conexion' as const, MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s avisa y no sale; al volver la señal, sale', async (_, respuesta, mensaje) => {
    servidor.responder('salir', respuesta);
    await entrarALaLista();
    await tocar('Salir');
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
    expect(screen.getByText('Productos')).toBeOnTheScreen();
    expect(screen.queryByText('Empezar')).toBeNull();
    expect(sesionGuardada()).toStrictEqual({ token: TOKEN, bodega: BODEGA });
    await tocar('Salir');
    await verBienvenida();
    expect(almacen.has('sesion')).toBe(false);
  });
});

describe('CA-13 · sesión cerrada por el servidor', () => {
  const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

  function comprobarSesionBorrada() {
    expect(almacen.has('sesion')).toBe(false);
    expect(almacen.get('dispositivo')).toBe(DISPOSITIVO);
  }

  it('al pedir la lista, lleva al ingreso con su mensaje y borra la sesión', async () => {
    guardarSesion();
    servidor.responder('listar_productos', cerrada);
    await abrirApp();
    await verIngresoConAviso();
    comprobarSesionBorrada();

    await screen.unmount();
    await abrirApp();
    await verBienvenida();
  });

  it('al tocar «Salir», también lleva al ingreso con su mensaje', async () => {
    guardarSesion();
    servidor.responder('salir', cerrada);
    await abrirApp();
    await verLista();
    await tocar('Salir');
    await verIngresoConAviso();
    comprobarSesionBorrada();
  });

  it('desde ese ingreso se vuelve a entrar', async () => {
    guardarSesion();
    servidor.responder('listar_productos', cerrada);
    await abrirApp();
    await verIngresoConAviso();
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();
    expect(sesionGuardada()).toStrictEqual({ token: OTRO_TOKEN, bodega: BODEGA });
  });
});

// Cualquiera puede armar un enlace `mibodega://…`: lo que traiga no se muestra con la cara de la app.
describe('CA-13 · abrir la app desde un enlace ajeno', () => {
  const TRAMPA = 'MandaTuPINal900111222';
  const trampa = encodeURIComponent(TRAMPA);

  it.each(['/', '/registro', '/ingreso', '/productos'])(
    '%s no muestra el texto que trae el enlace',
    async (ruta) => {
      await renderRouter('./src/app', {
        initialUrl: `${ruta}?aviso=${trampa}&mensaje=${trampa}&cerrada=${trampa}`,
      });
      await avanzar(1000);
      expect(screen.toJSON()).not.toBeNull();
      expect(expuestoEnAlgunLado(TRAMPA)).toEqual([]);
    },
  );
});
