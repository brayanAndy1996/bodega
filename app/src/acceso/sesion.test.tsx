// Ingreso, sesión guardada y salida: CA-13 (002) y CA-19 y CA-20 (003). «Salir» está en Ajustes.
import { fireEvent, renderRouter, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  BODEGA,
  campo,
  demora,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  irAAjustes,
  irAIngreso,
  irARegistro,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  ocupados,
  OTRO_TOKEN,
  prepararCelular,
  REGISTRO,
  sesionGuardada,
  tocable,
  tocar,
  TOKEN,
  UUID,
  volverDelFondo,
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

const verLista = async () => {
  await irALaLista();
  expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
  expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
  expect(screen.getByText(BODEGA.nombre)).toBeOnTheScreen();
};

const verBienvenida = async () => {
  await tocable('Empezar');
  await tocable('Ya tengo cuenta');
  expect(screen.queryByText('Leche inventada')).toBeNull();
};

const verIngresoConAviso = async () => {
  expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
  // Desde la 021, lo que pasó va en lugar del saludo (docs/diseno 20d).
  expect(screen.getByRole('header', { name: 'Ingresar' })).toBeOnTheScreen();
  await campo('Tu PIN');
  await campo('Tu celular');
  await campo('Tu PIN');
  expect(screen.queryByText('Leche inventada')).toBeNull();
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
    await tocable('Ajustes');
    expect(screen.queryByText('Empezar')).toBeNull();
    // 010: después de los productos bajan también los clientes. 014: «Inicio» pide las marcadas. 015:
    // y el resumen. 022: y el plan.
    const deInicio = [
      'listar_clientes',
      'ver_ventas_marcadas',
      'ver_resumen_dueno',
      'ver_suscripcion',
    ];
    const pedidos = servidor.pedidos.filter((p) => !deInicio.includes(p.operacion));
    expect(servidor.de('ver_resumen_dueno')).toMatchObject([
      { metodo: 'GET', ruta: '/v1/dueno/resumen', autorizacion: `Bearer ${TOKEN}`, cuerpo: null },
    ]);
    expect(pedidos).toHaveLength(1);
    expect(pedidos[0]).toMatchObject({
      metodo: 'GET',
      ruta: '/v1/productos',
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
    await verLista();
  });

  it('al cerrarla y abrirla tras registrarse entra directo a la lista', async () => {
    await irARegistro();
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await irALaLista();
    await screen.findByText('Leche inventada');
    await screen.unmount();

    await abrirApp();
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(screen.getByText(REGISTRO.nombre)).toBeOnTheScreen();
    expect(screen.queryByText('Empezar')).toBeNull();
    expect(servidor.de('registrar_bodega')).toHaveLength(1);
  });

  it.each([
    ['sin conexión', 'sin_conexion' as const, MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s lo dice en la lista y no cierra la sesión', async (_, respuesta, mensaje) => {
    guardarSesion();
    // Una para «Inicio» y otra por si la lista vuelve a pedirla.
    servidor.responder('listar_productos', respuesta, respuesta);
    await abrirApp();
    await irALaLista();
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
    expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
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

const verAjustes = async () => {
  await tocable('Cambiar mi PIN');
  await tocable('Salir');
  expect(screen.queryByText('Empezar')).toBeNull();
};

describe('CA-13 · salir', () => {
  async function entrarAAjustes() {
    guardarSesion();
    await irAAjustes();
  }

  it('cierra la sesión en el servidor, la borra y lleva a la bienvenida', async () => {
    await entrarAAjustes();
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
    await entrarAAjustes();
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
    await entrarAAjustes();
    const boton = await tocable('Salir');
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(500);
    expect(servidor.de('salir')).toHaveLength(1);
    expect(ocupados()).toEqual(['Salir']);
    soltar({ status: 204 });
    await verBienvenida();
    expect(servidor.de('salir')).toHaveLength(1);
  });

  it.each([
    ['sin conexión', 'sin_conexion' as const, MENSAJE.sinConexion],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ])('%s avisa y no sale; al volver la señal, sale', async (_, respuesta, mensaje) => {
    servidor.responder('salir', respuesta);
    await entrarAAjustes();
    await tocar('Salir');
    expect(await screen.findByText(mensaje)).toBeOnTheScreen();
    await verAjustes();
    expect(ocupados()).toEqual([]);
    expect(sesionGuardada()).toStrictEqual({ token: TOKEN, bodega: BODEGA });
    // No salió: la lista sigue ahí al volver, y desde Ajustes se puede probar otra vez.
    await tocar('Volver');
    await verLista();
    await tocar('Inicio');
    await tocar('Ajustes');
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
    await irAAjustes();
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

describe('CA-19 (003) · con sesión no se pide el PIN', () => {
  it('al abrir la app, y al volver a ella una hora después', async () => {
    guardarSesion();
    await abrirApp();
    await verLista();
    const sinPin = () => {
      expect(screen.queryByLabelText('Tu PIN')).toBeNull();
      expect(screen.queryByLabelText('Tu PIN de ahora')).toBeNull();
      expect(screen.queryByText('Hola de nuevo')).toBeNull();
    };
    sinPin();
    await volverDelFondo(3600);
    sinPin();
    expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
  });
});

describe('CA-20 (003) · un «sesion_cerrada» atrasado no borra nada ni cambia de pantalla', () => {
  const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);
  const NUEVA = { token: OTRO_TOKEN, bodega: BODEGA };

  function sinCambiarDePantalla() {
    expect(screen.queryByText('Hola de nuevo')).toBeNull();
    expect(screen.queryByLabelText('Tu PIN')).toBeNull();
    expect(screen.queryByText(MENSAJE.sesionCerrada)).toBeNull();
    expect(screen.queryByText('Empezar')).toBeNull();
  }

  it('si llega de la lista, con otra sesión ya guardada', async () => {
    guardarSesion();
    const soltar = servidor.retener('listar_productos');
    await abrirApp();
    await tocable('Ajustes');
    almacen.set('sesion', JSON.stringify(NUEVA));
    soltar(cerrada);
    await avanzar(1000);
    expect(sesionGuardada()).toStrictEqual(NUEVA);
    sinCambiarDePantalla();
    // Sigue en «Inicio».
    await tocable('Ajustes');

    await screen.unmount();
    await abrirApp();
    await verLista();
    expect(servidor.de('listar_productos').at(-1)!.autorizacion).toBe(`Bearer ${OTRO_TOKEN}`);
  });

  it('si llega de «Salir», con otra sesión ya guardada', async () => {
    guardarSesion();
    const soltar = servidor.retener('salir');
    await irAAjustes();
    await tocar('Salir');
    await avanzar(100);
    almacen.set('sesion', JSON.stringify(NUEVA));
    soltar(cerrada);
    await avanzar(1000);
    expect(sesionGuardada()).toStrictEqual(NUEVA);
    sinCambiarDePantalla();
    expect(screen.getByText('Te pedirá el PIN de ahora')).toBeOnTheScreen();
  });

  it('si la lista responde después de salir y volver a entrar', async () => {
    guardarSesion();
    const soltar = servidor.retener('listar_productos');
    await abrirApp();
    await tocar('Ajustes');
    await tocar('Salir');
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await verLista();
    soltar(cerrada);
    await avanzar(1000);
    expect(sesionGuardada()).toStrictEqual(NUEVA);
    sinCambiarDePantalla();
    expect(screen.getByText('Leche inventada')).toBeOnTheScreen();
  });
});

describe('CA-20 (003) · el celular no puede borrar la sesión', () => {
  const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

  /** El aviso está a la vista y nada se queda cargando ni ocupado. */
  async function verAvisoSinQuedarseCargando() {
    await avanzar(1000);
    expect(avisos()).toEqual([MENSAJE.noPudoCerrar]);
    expect(screen.queryByText('Cargando tus productos…')).toBeNull();
    expect(screen.queryByLabelText('Cargando')).toBeNull();
    expect(ocupados()).toEqual([]);
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  }

  it('cuando la lista responde «sesion_cerrada», avisa y deja probar de nuevo', async () => {
    guardarSesion();
    fallas.borrar.add('sesion');
    servidor.responder('listar_productos', cerrada);
    await abrirApp();
    await verAvisoSinQuedarseCargando();
    await tocable('Probar de nuevo');

    fallas.borrar.clear();
    servidor.responder('listar_productos', cerrada);
    await tocar('Probar de nuevo');
    await verIngresoConAviso();
    expect(almacen.has('sesion')).toBe(false);
  });

  it.each([
    ['con un 204', { status: 204 }],
    ['con «sesion_cerrada»', cerrada],
  ])('cuando «Salir» responde %s, avisa', async (_, respuesta) => {
    guardarSesion();
    servidor.responder('salir', respuesta);
    await irAAjustes();
    fallas.borrar.add('sesion');
    await tocar('Salir');
    await verAvisoSinQuedarseCargando();
  });
});

describe('CA-20 (003) · las pantallas nuevas sin sesión guardada', () => {
  it.each(['/ajustes', '/cambiar-pin'])('%s va a la bienvenida', async (ruta) => {
    await renderRouter('./src/app', { initialUrl: ruta });
    await avanzar(1000);
    await verBienvenida();
    expect(screen.queryByText('Te pedirá el PIN de ahora')).toBeNull();
    expect(screen.queryByLabelText('Tu PIN de ahora')).toBeNull();
    expect(servidor.pedidos).toEqual([]);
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

  // Las pantallas de la 003 piden sesión: se abren con ella.
  it.each([
    ['/ajustes', 'Te pedirá el PIN de ahora'],
    ['/cambiar-pin', 'Tu PIN de ahora'],
  ])('%s no muestra el texto que trae el enlace', async (ruta, propio) => {
    guardarSesion();
    await renderRouter('./src/app', {
      initialUrl: `${ruta}?aviso=${trampa}&mensaje=${trampa}&cerrada=${trampa}&listo=${trampa}`,
    });
    await avanzar(1000);
    expect(screen.getByText(propio)).toBeOnTheScreen();
    expect(expuestoEnAlgunLado(TRAMPA)).toEqual([]);
  });
});
