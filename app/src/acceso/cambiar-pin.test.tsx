// Cambiar PIN (003, CA-17 y CA-16; plan.md, «Pantallas», 22).
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  BODEGA,
  campo,
  demora,
  error,
  escrito,
  expuestoEnAlgunLado,
  fallas,
  guardarSesion,
  irACambiarPin,
  llenarCambio,
  llenarIngreso,
  MENSAJE,
  ocupados,
  OTRO_TOKEN,
  pasesGuardados,
  prepararCelular,
  sesionGuardada,
  tocable,
  tocar,
  TOKEN,
  type Respuesta,
  irALaLista,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

const PINES = ['480216', '135790'];
const PASES = JSON.stringify([['900480317', TOKEN, BODEGA.id]]);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  guardarSesion();
  almacen.set('pases', PASES);
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  // Ningún PIN ni el token quedan a la vista, en ventanas de aviso ni en el registro.
  for (const secreto of [...PINES, TOKEN]) expect(expuestoEnAlgunLado(secreto)).toEqual([]);
  jest.restoreAllMocks();
});

const cambiar = () => tocar('Cambiar mi PIN');
const cambios = () => servidor.de('cambiar_pin');

async function verLoEscrito(actual = '480216', nuevo = '135790', repetido = nuevo) {
  expect(await escrito('Tu PIN de ahora')).toBe(actual);
  expect(await escrito('Tu PIN nuevo')).toBe(nuevo);
  expect(await escrito('Repite tu PIN nuevo')).toBe(repetido);
}

async function verAjustesConListo() {
  expect(await screen.findByText(MENSAJE.pinCambiado)).toBeOnTheScreen();
  expect(screen.getByText('Te pedirá el PIN de ahora')).toBeOnTheScreen();
  expect(screen.queryByLabelText('Tu PIN de ahora')).toBeNull();
}

describe('CA-17 · con 204', () => {
  it('envía los dos PIN con el token, vuelve a Ajustes con «Listo» y sigue en la sesión', async () => {
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    await verAjustesConListo();

    expect(cambios()).toHaveLength(1);
    expect(cambios()[0]).toMatchObject({
      metodo: 'PUT',
      ruta: '/v1/pin',
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(cambios()[0]!.cuerpo).toStrictEqual({ actual: '480216', nuevo: '135790' });
    expect(sesionGuardada()).toStrictEqual({ token: TOKEN, bodega: BODEGA });
    expect(pasesGuardados()).toStrictEqual([['900480317', TOKEN, BODEGA.id]]);
    expect([...almacen.values()].join()).not.toContain('135790');

    // La pantalla de cambiar no queda atrás: «Volver» lleva a la lista.
    await tocar('Volver');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(screen.queryByLabelText('Tu PIN de ahora')).toBeNull();
  });
});

describe('CA-17 · antes de enviar', () => {
  it('con los PIN nuevos distintos no envía nada, lo dice y no borra lo escrito', async () => {
    await irACambiarPin();
    await llenarCambio('480216', '135790', '135791');
    await cambiar();
    expect(await screen.findByText(MENSAJE.pinNuevosDistintos)).toBeOnTheScreen();
    await avanzar(1000);
    expect(cambios()).toEqual([]);
    await verLoEscrito('480216', '135790', '135791');
    expect(expuestoEnAlgunLado('135791')).toEqual([]);
    // Al corregir, el mismo botón sí envía.
    await llenarCambio();
    await cambiar();
    await verAjustesConListo();
    expect(cambios()).toHaveLength(1);
  });

  it.each([
    ['sin el PIN de ahora', ['', '135790', '135790']],
    ['sin el PIN nuevo', ['480216', '', '']],
    ['sin repetirlo', ['480216', '135790', '']],
    ['un PIN de ahora de 5 números', ['48021', '135790', '135790']],
    ['un PIN nuevo de 5 números', ['480216', '13579', '13579']],
  ])('%s no envía nada', async (_, [actual, nuevo, repetido]) => {
    await irACambiarPin();
    await llenarCambio(actual, nuevo, repetido);
    await fireEvent.press(await tocable('Cambiar mi PIN'));
    await avanzar(1000);
    expect(servidor.de('cambiar_pin')).toEqual([]);
    await llenarCambio();
    await cambiar();
    await verAjustesConListo();
    expect(cambios()).toHaveLength(1);
  });

  it('tocar dos veces envía un solo pedido, y el botón queda ocupado', async () => {
    const soltar = servidor.retener('cambiar_pin');
    await irACambiarPin();
    await llenarCambio();
    const boton = await tocable('Cambiar mi PIN');
    demora.ms = 200;
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(1000);
    expect(cambios()).toHaveLength(1);
    expect(ocupados()).toEqual(['Cambiar mi PIN']);
    await fireEvent.press(boton);
    await avanzar(1000);
    expect(cambios()).toHaveLength(1);
    soltar({ status: 204 });
    await avanzar(1000);
    await verAjustesConListo();
    expect(cambios()).toHaveLength(1);
  });
});

describe('CA-17 · el servidor no cambia el PIN', () => {
  async function fallar(respuesta: Respuesta, aviso: string) {
    servidor.responder('cambiar_pin', respuesta);
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    expect(await screen.findByText(aviso)).toBeOnTheScreen();
    expect(avisos()).toEqual([aviso]);
    expect(screen.queryByText(MENSAJE.pinCambiado)).toBeNull();
    expect(ocupados()).toEqual([]);
    expect(sesionGuardada()).toStrictEqual({ token: TOKEN, bodega: BODEGA });
  }

  it('con un 403 no sale de la app y vacía solo el PIN de ahora', async () => {
    await fallar(error(403, 'pin_actual_errado', MENSAJE.pinActualErrado), MENSAJE.pinActualErrado);
    await verLoEscrito('', '135790');
    await fireEvent.changeText(screen.getByLabelText('Tu PIN de ahora'), '480216');
    await cambiar();
    await verAjustesConListo();
    expect(cambios()).toHaveLength(2);
  });

  it.each<[string, Respuesta, string]>([
    ['422 pin_facil', error(422, 'pin_facil', MENSAJE.pinFacil), MENSAJE.pinFacil],
    ['422 pin_igual', error(422, 'pin_igual', MENSAJE.pinIgual), MENSAJE.pinIgual],
    // La base pudo guardar el cambio sin alcanzar a responder.
    ['503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.cambioSinConexion],
    [
      '429, con la espera',
      error(429, 'demasiados_intentos', MENSAJE.demasiados, 900),
      `${MENSAJE.demasiados} Podrás probar otra vez en 15 minutos.`,
    ],
    ['sin conexión', 'sin_conexion', MENSAJE.cambioSinConexion],
    ['una respuesta que no cumple el contrato', { status: 200, texto: '<html></html>' }, MENSAJE.cambioSinConexion],
  ])('con %s avisa sin borrar lo escrito, y se puede volver a probar', async (_, respuesta, aviso) => {
    await fallar(respuesta, aviso);
    await verLoEscrito();
    expect(screen.queryByText('Espera un momento')).toBeNull();
    await cambiar();
    await verAjustesConListo();
    expect(cambios()).toHaveLength(2);
  });

  it('si no contesta en 10 segundos, dice que el PIN tal vez ya cambió', async () => {
    servidor.responder('cambiar_pin', 'colgado');
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    await avanzar(9000);
    expect(screen.queryByText(MENSAJE.cambioSinConexion)).toBeNull();
    await avanzar(1500);
    expect(screen.getByText(MENSAJE.cambioSinConexion)).toBeOnTheScreen();
    await verLoEscrito();
  });
});

describe('CA-17 · quien vuelve atrás antes de la respuesta', () => {
  // Puede estar sacando un celular robado: tiene que saber si el PIN cambió.
  const LISTO = 'Listo. Tu PIN cambió.';

  async function volverAntes() {
    const soltar = servidor.retener('cambiar_pin');
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    await tocar('Volver');
    await tocable('Salir');
    expect(screen.queryByText(LISTO)).toBeNull();
    return async (respuesta: Respuesta) => {
      soltar(respuesta);
      await avanzar(1000);
    };
  }

  it.each<[string, Respuesta, string]>([
    ['cambió', { status: 204 }, LISTO],
    ['no cambió', error(403, 'pin_actual_errado', MENSAJE.pinActualErrado), MENSAJE.pinActualErrado],
    ['no hubo respuesta', 'sin_conexion', MENSAJE.cambioSinConexion],
  ])('si %s, Ajustes lo dice apenas se sabe, una sola vez', async (_, respuesta, texto) => {
    const responder = await volverAntes();
    await responder(respuesta);
    expect(screen.getAllByText(texto)).toHaveLength(1);

    await tocar('Volver');
    await tocar('Ajustes');
    await tocable('Salir');
    expect(screen.queryByText(texto)).toBeNull();
  });

  // Desde la 021, «Inicio» también lo dice: ya no espera a que se abra Ajustes.
  it('si ya está en Inicio, lo dice ahí apenas se sabe, y Ajustes ya no', async () => {
    const responder = await volverAntes();
    await tocar('Volver');
    await tocable('Ajustes');
    await responder({ status: 204 });
    expect(screen.getAllByText(LISTO)).toHaveLength(1);
    await tocar('Ajustes');
    await tocable('Salir');
    expect(screen.queryByText(LISTO)).toBeNull();
  });

  it('si la persona sale, no le aparece a la cuenta que entra después', async () => {
    const responder = await volverAntes();
    await tocar('Volver');
    await tocable('Ajustes');
    await responder({ status: 204 });
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await screen.unmount();
    await abrirApp();
    await llenarIngreso();
    await tocar('Ingresar');
    await tocar('Ajustes');
    await tocable('Salir');
    expect(screen.queryByText(LISTO)).toBeNull();
  });
});

describe('CA-16 (003) · un 429 sin «espera_segundos»', () => {
  it('muestra solo el mensaje, como aviso, sin borrar lo escrito', async () => {
    servidor.responder('cambiar_pin', error(429, 'demasiados_intentos', MENSAJE.demasiados));
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    await screen.findByText(MENSAJE.demasiados);
    expect(avisos()).toEqual([MENSAJE.demasiados]);
    expect(screen.queryByText(/Podrás probar/)).toBeNull();
    await verLoEscrito();
  });
});

describe('CA-17 y CA-20 · la sesión ya estaba cerrada', () => {
  const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);

  it('lleva al ingreso con su mensaje y borra la sesión, no los pases', async () => {
    servidor.responder('cambiar_pin', cerrada);
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    // Desde la 021, lo que pasó va en lugar del saludo (docs/diseno 20d).
    expect(screen.getByRole('header', { name: 'Ingresar' })).toBeOnTheScreen();
    await campo('Tu PIN');
    expect(almacen.has('sesion')).toBe(false);
    expect(pasesGuardados()).toStrictEqual([['900480317', TOKEN, BODEGA.id]]);
  });

  it('si el celular no puede borrar la sesión, lo dice y no queda ocupado', async () => {
    servidor.responder('cambiar_pin', cerrada);
    await irACambiarPin();
    await llenarCambio();
    fallas.borrar.add('sesion');
    await cambiar();
    await avanzar(1000);
    expect(avisos()).toEqual([MENSAJE.noPudoCerrar]);
    expect(ocupados()).toEqual([]);
  });

  it('si llega atrasado, no borra una sesión más nueva ni cambia de pantalla', async () => {
    const soltar = servidor.retener('cambiar_pin');
    await irACambiarPin();
    await llenarCambio();
    await cambiar();
    await avanzar(100);
    const nueva = { token: OTRO_TOKEN, bodega: BODEGA };
    almacen.set('sesion', JSON.stringify(nueva));
    soltar(cerrada);
    await avanzar(1000);
    expect(sesionGuardada()).toStrictEqual(nueva);
    expect(screen.getByLabelText('Tu PIN de ahora')).toBeOnTheScreen();
    expect(screen.queryByText('Hola de nuevo')).toBeNull();
    expect(screen.queryByLabelText('Tu PIN')).toBeNull();
    expect(screen.queryByText(MENSAJE.sesionCerrada)).toBeNull();
  });
});
