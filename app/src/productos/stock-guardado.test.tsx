// CA-23 (spec 005): tras anotar, editar y ver costos, ni `catalogo.db` ni `expo-secure-store`
// tienen un costo, un pago o un proveedor; tras «Salir», tampoco la memoria ni la pantalla. Se
// revisa todo lo que recibieron los dobles de SQLite y del guardado seguro.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  error,
  escribir,
  escrito,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  irALaLista,
} from '../acceso/tests/apoyo';
import { delDuenoEnElCelular, enElArchivo } from './tests/catalogo';
import { abrirNuevo, tarjeta } from './tests/pantallas';
import {
  cuantoEscrito,
  encima,
  enviar,
  escribirCuanto,
  PAN,
  perderRespuesta,
  salirYEntrar,
  seLeen,
  TXT,
} from './tests/stock';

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

const PAGO = '¿Cuánto pagaste por todo? (opcional)';
const QUIEN = '¿A quién le compraste? (opcional)';
const PROVEEDOR = 'Distribuidora Zafiro';

/** Montos que no pueden salir de otra cosa, en céntimos y como se leen. */
const DEL_DUENO = [87654, 76543, 987654, 65432, '876.54', '765.43', '9876.54', '654.32', 'Zafiro'];
const EN_PANTALLA = ['876.54', '765.43', '9876.54', '654.32', 'Zafiro', '197.53'];

const nadaEnElCelular = () => expect(delDuenoEnElCelular(DEL_DUENO)).toEqual([]);
const nadaEnPantalla = () => {
  for (const valor of EN_PANTALLA) expect(expuestoEnAlgunLado(valor)).toEqual([]);
};

async function abrirPan() {
  await fireEvent.press(await tarjeta(PAN.nombre));
  await tocable('Editar producto');
}

/** Crear con costo, verlo, cambiarlo, anotar una llegada pagada y dejar otra sin respuesta. */
async function usarTodo() {
  await abrirNuevo(servidor, [PAN]);
  // Un nombre que no contenga ninguna de las palabras que se buscan en el celular.
  await escribir('Nombre', 'Producto recién creado');
  await escribir('Precio de venta', '999.99');
  await escribir('Te costó', '876.54');
  await escribir('¿Cuántos tienes ahora?', '5');
  await tocar('Guardar producto');
  await avanzar(300);
  await seLeen('S/ 876.54', 'te cuesta');

  await tocar('Editar producto');
  await avanzar(500);
  expect(await escrito('Te costó')).toBe('876.54');
  await escribir('Te costó', '765.43');
  await tocar('Guardar producto');
  await avanzar(300);
  await seLeen('S/ 765.43', 'te cuesta');

  await tocar('Volver');
  await abrirPan();
  await tocar('Llegó más');
  await escribirCuanto('50');
  await escribir(PAGO, '9876.54');
  await escribir(QUIEN, PROVEEDOR);
  await enviar();
  // 987654 céntimos entre 50 son 197.53.
  await seLeen('S/ 197.53', 'te cuesta');

  await tocar('Llegó más');
  await escribirCuanto('3');
  await escribir(PAGO, '654.32');
  await escribir(QUIEN, PROVEEDOR);
  perderRespuesta('/v1/dueno/llegadas/');
  await enviar();
  await avanzar(31_000);
}

describe('CA-23 · nada del dueño queda en el celular', () => {
  it('ni al crear, ni al ver, ni al editar, ni al anotar', async () => {
    await usarTodo();
    // Sí llegó al servidor, y el celular sí guardó el catálogo al día.
    expect(servidor.compras()).toHaveLength(2);
    expect(servidor.compras()[0]).toMatchObject({ pagado: 987654, proveedor: PROVEEDOR });
    expect(enElArchivo()).toContain('Producto recién creado');
    // El producto va como texto dentro de su fila: las comillas salen escapadas.
    expect(enElArchivo()).toMatch(/stock\\*":99/);
    expect(almacen.has('sesion')).toBe(true);
    nadaEnElCelular();
  });

  it('tras «Salir», tampoco en la memoria ni en la pantalla', async () => {
    await usarTodo();
    await tocar('Cerrar');
    await salirYEntrar(PAN.nombre);
    nadaEnElCelular();
    nadaEnPantalla();

    // Sin poder pedirlo otra vez, no queda de dónde mostrarlo.
    for (let i = 0; i < 6; i += 1) {
      servidor.responder(
        'ver_producto_dueno',
        error(503, 'no_disponible', MENSAJE.noDisponible),
      );
    }
    await abrirPan();
    expect(await screen.findByText(TXT.sinCostoPorRed)).toBeOnTheScreen();
    nadaEnPantalla();
    await tocar('Llegó más');
    await avanzar(500);
    expect(await cuantoEscrito()).toBe('');
    expect(await escrito(PAGO)).toBe('');
    expect(await escrito(QUIEN)).toBe('');
    expect(encima().queryByText(/queda lo que te costaba/)).toBeNull();
    nadaEnPantalla();
    await tocar('Cerrar');
    await tocar('Editar producto');
    await avanzar(500);
    expect(await escrito('Te costó')).toBe('');
    nadaEnPantalla();
  });

  it('con `sesion_cerrada` tampoco', async () => {
    await usarTodo();
    servidor.responder(
      'recibir_mercaderia_dueno',
      error(401, 'sesion_cerrada', MENSAJE.sesionCerrada),
    );
    await enviar();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    nadaEnElCelular();
    nadaEnPantalla();
    await escribir('Tu celular', '900480317');
    await escribir('Tu PIN', '480216');
    await tocar('Ingresar');
    await irALaLista();
    await screen.findByText(PAN.nombre);
    await abrirPan();
    await tocar('Llegó más');
    await avanzar(500);
    expect(await cuantoEscrito()).toBe('');
    expect(await escrito(PAGO)).toBe('');
    expect(await escrito(QUIEN)).toBe('');
  });
});
