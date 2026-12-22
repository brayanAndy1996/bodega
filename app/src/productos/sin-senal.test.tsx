// Cada pantalla sin señal (spec 007, CA-16, CA-17 y CA-22; plan.md, «Sin señal, pantalla por
// pantalla»): avisa arriba, antes de llenar nada, el botón está apagado y al volver la señal se
// enciende solo, con lo escrito. Van las filas de la tabla en su orden; «Ventas por enviar» está en
// `ventas/por-enviar.test.tsx` y «Salir» en `acceso/sin-senal.test.tsx`.
import { fireEvent, screen } from 'expo-router/testing-library';

import tokens from '../../../docs/diseno/tokens.json';

import {
  avanzar,
  campo,
  error,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import {
  apagado,
  conSenal,
  enOrden,
  sinSenal,
  TEXTO_007 as T,
  vuelveLaSenal,
} from '../ventas/tests/sin-senal';
import {
  abrirInicio,
  agregar,
  arrancar,
  escanear,
  irACobrar,
  irAEscanear,
  leido,
  pulsar,
  seLee,
  confirmar,
  ventaTrabada,
  vender,
} from '../ventas/tests/pantallas';
import { GASEOSA, LECHE, PAN } from '../ventas/tests/ventas';
import { elegir, escapar } from './tests/pantallas';
import { botonDeHoja, casillaDeCantidad, cuantoEscrito, escribirCuanto } from './tests/stock';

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

const HOY = Date.parse('2026-12-22T15:42:00Z');
const AYER_A_LAS_640 = Date.parse('2026-12-21T23:40:00Z');
const NUEVO = '7750182002837';

async function detalle(nombre: string) {
  await pulsar('Productos');
  await pulsar(new RegExp(escapar(nombre)));
  await tocable('Editar producto');
}

describe('CA-16 · Inicio, Escanear, Venta, Cobrar y Venta lista: se vende', () => {
  it('una venta entera sin señal, y el código que no está guardado dice que necesita internet', async () => {
    await sinSenal(servidor, HOY);
    await pulsar(agregar('Huevo'));
    await irACobrar();
    await confirmar();
    await pulsar('Nueva venta');
    await tocable('Escribir el número');
    await escanear({ codigo: NUEVO });
    await avanzar(3000);
    await seLee('Para buscarlo o crearlo necesitas internet.');
    expect(servidor.ventas()).toEqual([]);
    await pulsar('Volver');
    await seLee('Falta enviar 1 venta');
  });
});

describe('CA-17 · «Productos» dice de cuándo es la lista', () => {
  async function productos(lista: number | null, contacto = AYER_A_LAS_640) {
    await sinSenal(servidor, HOY, { conexion: { contacto, lista, visto: contacto } });
    await pulsar('Productos');
  }

  it.each([
    ['de ayer', AYER_A_LAS_640, 'ayer, 6:40 p. m.'],
    ['de hoy', HOY - 60 * 60_000, 'hoy, 9:42 a. m.'],
    ['de antes', Date.parse('2026-12-20T23:40:00Z'), '20 de diciembre, 6:40 p. m.'],
  ])('%s', async (_, lista, cuando) => {
    await productos(lista);
    await seLee(`Sin internet. Precios y stock de ${cuando}`, LECHE.nombre);
    expect(leido()).not.toContain('Estos son los productos guardados');
  });

  it('vale la hora de la lista, no la del último contacto', async () => {
    await sinSenal(servidor, HOY, {
      conexion: { contacto: HOY - 60_000, lista: AYER_A_LAS_640, visto: HOY - 60_000 },
    });
    await pulsar('Productos');
    await seLee('Sin internet. Precios y stock de ayer, 6:40 p. m.');
  });

  it('si no se sabe la fecha, la nota de antes', async () => {
    await productos(null);
    await seLee('Sin internet. Estos son los productos guardados en tu celular.');
    expect(leido()).not.toContain('Precios y stock de');
  });

  it('al vender no se avisa producto por producto', async () => {
    await sinSenal(servidor, HOY, { conexion: { contacto: AYER_A_LAS_640 } });
    await pulsar(agregar('Huevo'));
    expect(leido()).not.toContain('Precios y stock');
    await irAEscanear();
    await escanear(LECHE);
    expect(leido()).not.toMatch(/Precios y stock|necesitas internet/i);
    await irACobrar();
    expect(leido()).not.toMatch(/Precios y stock|Sin internet/);
  });

  it('al volver la señal la nota se va', async () => {
    await productos(AYER_A_LAS_640);
    await seLee('Precios y stock de ayer');
    await vuelveLaSenal(servidor);
    expect(leido()).not.toContain('Sin internet');
  });
});

describe('CA-16 · «+» y el detalle', () => {
  it('«+» abre el formulario, que lo dice', async () => {
    const app = await sinSenal(servidor, HOY);
    await pulsar('Productos');
    await pulsar('Producto nuevo');
    expect(app.getPathname()).toBe('/producto/nuevo');
    await seLee(T.necesitaGuardar);
  });

  it('el detalle muestra precio, stock y barras, y dice que el costo necesita internet', async () => {
    await sinSenal(servidor, HOY);
    await detalle(LECHE.nombre);
    await seLee('S/ 4.50', '24', LECHE.codigo);
    await seLee('necesitas internet');
  });
});

describe('CA-16 · Producto nuevo y Editar: el aviso va arriba', () => {
  async function nuevo() {
    await sinSenal(servidor, HOY);
    await pulsar('Productos');
    await pulsar('Producto nuevo');
    await campo('Nombre');
    await avanzar(1000);
  }

  it('antes de los campos, una sola vez, y el botón apagado', async () => {
    await nuevo();
    enOrden('Producto nuevo', T.necesitaGuardar, 'Código de barras', 'Nombre', 'Guardar producto');
    expect(screen.getAllByText(T.necesitaGuardar)).toHaveLength(1);
    expect(apagado('Guardar producto')).toBe(true);
  });

  it('en «Editar producto», igual', async () => {
    await sinSenal(servidor, HOY);
    await detalle(GASEOSA.nombre);
    await pulsar('Editar producto');
    await campo('Nombre');
    enOrden('Editar producto', T.necesitaGuardar, 'Código de barras', 'Guardar producto');
    expect(screen.getAllByText(T.necesitaGuardar)).toHaveLength(1);
    expect(apagado('Guardar producto')).toBe(true);
  });

  it('al volver la señal se enciende solo y lo escrito sigue', async () => {
    await nuevo();
    await escribir('Nombre', 'Galletas de prueba');
    await escribir('Precio de venta', '2.50');
    await pulsar('Guardar producto');
    expect(servidor.de('guardar_producto_dueno')).toEqual([]);
    servidor.cortado = false;
    await avanzar(6000);
    expect(apagado('Guardar producto')).toBe(false);
    expect(screen.queryByText(T.necesitaGuardar)).toBeNull();
    expect(await escrito('Nombre')).toBe('Galletas de prueba');
    expect(await escrito('Precio de venta')).toBe('2.50');
    expect(servidor.de('guardar_producto_dueno')).toEqual([]);
  });

  it('con internet no lo dice', async () => {
    await abrirInicio(servidor);
    await pulsar('Productos');
    await pulsar('Producto nuevo');
    await campo('Nombre');
    expect(screen.queryByText(T.necesitaGuardar)).toBeNull();
  });
});

describe('CA-16 · Llegó mercadería, Corregir y Contar', () => {
  it.each([
    ['Llegó más', GASEOSA.nombre],
    ['Corregir', GASEOSA.nombre],
    ['Contar', 'Vela misionera'],
  ])('«%s»: se mira, avisa, el botón apagado; al volver la señal, lo escrito sigue', async (abrir, nombre) => {
    await sinSenal(servidor, HOY);
    await detalle(nombre);
    await pulsar(abrir);
    await casillaDeCantidad();
    await avanzar(1000);
    await seLee(T.necesitaGuardar);
    await escribirCuanto('7');
    const guardar = async () => (await botonDeHoja()).props.accessibilityState as { disabled?: boolean };
    expect((await guardar()).disabled).toBe(true);
    servidor.cortado = false;
    await avanzar(6000);
    expect((await guardar()).disabled).toBe(false);
    expect(await cuantoEscrito()).toBe('7');
  });
});

describe('CA-16 · Cambiar mi PIN', () => {
  async function aCambiar() {
    await pulsar('Ajustes');
    await pulsar('Cambiar mi PIN');
    await campo('Tu PIN de ahora');
    await avanzar(1000);
  }

  it('arriba lo dice, antes de los campos, con el botón apagado', async () => {
    await sinSenal(servidor, HOY);
    await aCambiar();
    enOrden('Cambiar mi PIN', T.necesitaPin, 'Tu PIN de ahora', 'Tu PIN nuevo');
    expect(apagado('Cambiar mi PIN')).toBe(true);
  });

  it('si la señal se fue después de abrir la app, lo dice al entrar', async () => {
    await conSenal(servidor, HOY);
    servidor.cortado = true;
    await aCambiar();
    await seLee(T.necesitaPin);
    expect(apagado('Cambiar mi PIN')).toBe(true);
  });

  it('al volver la señal se enciende solo y lo escrito sigue', async () => {
    await sinSenal(servidor, HOY);
    await aCambiar();
    await escribir('Tu PIN de ahora', '480216');
    await escribir('Tu PIN nuevo', '135790');
    await escribir('Repite tu PIN nuevo', '135790');
    await pulsar('Cambiar mi PIN');
    expect(servidor.de('cambiar_pin')).toEqual([]);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado('Cambiar mi PIN')).toBe(false);
    expect(leido()).not.toContain(T.necesitaPin);
    expect(await escrito('Tu PIN de ahora')).toBe('480216');
    expect(await escrito('Repite tu PIN nuevo')).toBe('135790');
  });

  it('con internet no lo dice', async () => {
    await abrirInicio(servidor);
    await aCambiar();
    expect(leido()).not.toContain(T.necesitaPin);
    expect(apagado('Cambiar mi PIN')).toBe(false);
  });
});

describe('CA-16 · Ingreso y Registro dicen siempre que necesitan internet', () => {
  const PANTALLAS = [
    ['/ingreso', T.necesitaEntrar, 'Ingresar'],
    ['/registro', T.necesitaCrear, 'Crear mi bodega'],
  ] as const;

  const colorDe = (texto: string) => {
    const { style } = screen.getByText(texto).props as { style: unknown };
    return (Object.assign({}, ...[style].flat(9)) as { color?: string }).color;
  };

  it.each(PANTALLAS)('%s: en gris, sobre el botón, y sin apagarlo', async (ruta, frase, boton) => {
    await arrancar(HOY, ruta);
    await seLee(frase);
    const todo = leido();
    // La frase va antes del último rótulo del botón.
    expect(todo.indexOf(frase)).toBeGreaterThan(-1);
    expect(todo.indexOf(frase)).toBeLessThan(todo.lastIndexOf(boton));
    expect(colorDe(frase)).toBe(tokens.color.tintaSuave);
    expect(apagado(boton)).toBe(false);
  });

  it.each(PANTALLAS)('%s: también sin señal', async (ruta, frase) => {
    servidor.cortado = true;
    await arrancar(HOY, ruta);
    await seLee(frase);
  });
});

describe('CA-16 · Bienvenida y Celular bloqueado no dicen nada de internet', () => {
  it('la bienvenida sin señal', async () => {
    servidor.cortado = true;
    await arrancar(HOY);
    await tocable('Empezar');
    expect(leido()).not.toContain('necesitas internet');
  });

  it('el celular bloqueado', async () => {
    servidor.responder('ingresar', error(429, 'demasiados_intentos', MENSAJE.demasiadosIngresos, 600));
    await arrancar(HOY, '/ingreso');
    await escribir('Tu celular', '900480317');
    await escribir('Tu PIN', '480216');
    await pulsar('Ingresar');
    await seLee(MENSAJE.demasiadosIngresos);
    expect(leido()).not.toContain('necesitas internet');
  });
});

describe('CA-22 · pasar a kilo con una venta suya por enviar', () => {
  const ESPERA =
    'Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.';
  const guardados = () => servidor.de('guardar_producto_dueno');

  async function editarGaseosa() {
    await detalle(GASEOSA.nombre);
    await pulsar('Editar producto');
    await campo('Nombre');
    await avanzar(1000);
  }
  async function guardar(ms: number) {
    await fireEvent.press(await tocable('Guardar producto'));
    await avanzar(ms);
  }

  async function aKilo() {
    await editarGaseosa();
    await elegir('Por kilo');
    await escribir('Precio del kilo', '6.00');
  }

  it('si no entra, no se guarda, conserva lo escrito y dice que espere; luego va primero la venta', async () => {
    await abrirInicio(servidor);
    const id = await ventaTrabada(servidor, [GASEOSA, 2]);
    await aKilo();
    await guardar(500);
    await seLee(ESPERA);
    expect(guardados()).toEqual([]);
    expect(await escrito('Precio del kilo')).toBe('6.00');
    expect(servidor.producto(GASEOSA.id).se_vende_por).toBe('unidad');

    servidor.trabadas.delete(id);
    await guardar(1000);
    expect(guardados()).toHaveLength(1);
    expect(servidor.ventas().map((v) => v.id)).toEqual([id]);
    const orden = servidor.pedidos
      .filter((p) => p.operacion === 'vender' || p.operacion === 'guardar_producto_dueno')
      .map((p) => p.operacion);
    expect(orden.slice(-2)).toEqual(['vender', 'guardar_producto_dueno']);
    expect(servidor.producto(GASEOSA.id).se_vende_por).toBe('kilo');
    expect(servidor.ventas()[0]!.marcas).toEqual([]);
  });

  it('espera 3 segundos como máximo a que se envíe', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [GASEOSA, 2]);
    await aKilo();
    servidor.responder('vender', 'colgado');
    await guardar(2500);
    expect(screen.queryByText(ESPERA)).toBeNull();
    await avanzar(800);
    await seLee(ESPERA);
    expect(guardados()).toEqual([]);
  });

  it('cambiar solo el precio no espera', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [GASEOSA, 2]);
    await editarGaseosa();
    await escribir('Precio de venta', '3.50');
    servidor.responder('vender', 'colgado');
    await guardar(500);
    expect(guardados()).toHaveLength(1);
    expect(screen.queryByText(ESPERA)).toBeNull();
  });

  it('la venta de otro producto no lo detiene', async () => {
    await abrirInicio(servidor);
    await ventaTrabada(servidor, [PAN, 2]);
    await aKilo();
    await guardar(3500);
    expect(guardados()).toHaveLength(1);
    expect(screen.queryByText(ESPERA)).toBeNull();
  });

  it('una no aceptada tampoco', async () => {
    await abrirInicio(servidor);
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await vender([GASEOSA, 2]);
    await irACobrar();
    await confirmar();
    await pulsar('Volver al inicio');
    await aKilo();
    await guardar(1000);
    expect(guardados()).toHaveLength(1);
    expect(screen.queryByText(ESPERA)).toBeNull();
  });
});
