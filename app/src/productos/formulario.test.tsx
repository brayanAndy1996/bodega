// 11b Producto nuevo y Editar producto (spec 004): CA-19, CA-17 (formulario) y CA-20. Textos:
// plan.md, «Pantallas»; precios y avisos: valores.md. Desde la 005 la app guarda por la ruta del
// dueño, con el producto dentro de `datos`; lo propio del costo y del stock está en
// `stock-formulario.test.tsx`.
import { fireEvent, screen } from 'expo-router/testing-library';
import { BackHandler } from 'react-native';

import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  campo,
  choque,
  error,
  escribir,
  escrito,
  llenarIngreso,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  tocable,
  tocar,
  UUID,
  type Respuesta,
  irALaLista,
} from '../acceso/tests/apoyo';
import { camara, enfocar } from '../tests/expo-camera';
import { conControl, DE_LA_TABLA, FRANCES, GLORIA, PINA, unProducto } from './tests/datos';
import {
  abrirEdicion,
  abrirEscaner,
  abrirNuevo,
  camaraEncendida,
  elegida,
  elegir,
  reabrirSinInternet,
  salirDeCasilla,
  tarjeta,
  TEXTO,
  tarjetaVerde,
} from './tests/pantallas';
import { sinNulos } from './tests/stock';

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
  expect(servidor.de('guardar_producto')).toEqual([]);
  jest.restoreAllMocks();
});

const NUEVO = '7750182002837';
const PAPA = unProducto(9, { nombre: 'Papa amarilla', se_vende_por: 'kilo', precio: 350 });

type Llenado = { codigo?: string; nombre?: string; precio?: string; forma?: string };

async function llenar({ codigo, nombre = 'Huevo suelto', precio = '4.50', forma }: Llenado = {}) {
  if (codigo !== undefined) await escribir('Código de barras', codigo);
  await escribir('Nombre', nombre);
  if (forma) await elegir(forma);
  await escribir(rotuloDelPrecio(forma), precio);
}

const rotuloDelPrecio = (forma?: string) =>
  forma === 'Por kilo' ? 'Precio del kilo' : 'Precio de venta';

async function verLoEscrito({
  codigo = '',
  nombre = 'Huevo suelto',
  precio = '4.50',
  forma,
}: Llenado = {}) {
  expect(await escrito('Código de barras')).toBe(codigo);
  expect(await escrito('Nombre')).toBe(nombre);
  expect(await escrito(rotuloDelPrecio(forma))).toBe(precio);
}

async function guardar() {
  await tocar('Guardar producto');
  await avanzar(300);
}

const guardados = () => servidor.de('guardar_producto_dueno');
const idDe = (ruta: string) => ruta.split('/').pop()!;
/** El cuerpo sin los opcionales en `null`, que valen lo mismo que no ir. */
const cuerpo = (n: number) => sinNulos(guardados()[n]!.cuerpo) as { datos: object };
/** El producto que va dentro. */
const datos = (n: number) => cuerpo(n).datos as Record<string, unknown>;
/** Lo que responde el dueño cuando sale bien. */
const comoDueno = (producto: unknown) => ({ producto, costo: null });
const boton = () => tocable('Guardar producto');

/** El detalle, al llegar de guardar. */
async function verGuardado(app: { getPathname(): string }, id: string) {
  expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
  await tocable('Editar producto');
  expect(app.getPathname()).toBe(`/producto/${id}`);
}

const otroAviso = /ya es de/;

describe('CA-20 · el formulario nuevo', () => {
  it('empieza vacío y por unidad', async () => {
    await abrirNuevo(servidor);
    expect(screen.getByText('Producto nuevo')).toBeOnTheScreen();
    await verLoEscrito({ nombre: '', precio: '' });
    expect(await elegida('Por unidad')).toBe(true);
    expect(await elegida('Por kilo')).toBe(false);
    expect(screen.queryByLabelText('Precio del kilo')).toBeNull();
    expect(avisos()).toEqual([]);
  });

  it('«Por kilo» queda elegido y pide «Precio del kilo»', async () => {
    await abrirNuevo(servidor);
    await elegir('Por kilo');
    expect(await elegida('Por kilo')).toBe(true);
    expect(await elegida('Por unidad')).toBe(false);
    expect(await escrito('Precio del kilo')).toBe('');
    expect(screen.queryByLabelText('Precio de venta')).toBeNull();
  });

  it('el precio pide un teclado que deje escribir punto o coma', async () => {
    await abrirNuevo(servidor);
    const { props } = await campo('Precio de venta');
    expect(['decimal-pad', 'numeric', 'decimal']).toContain(props.keyboardType ?? props.inputMode);
  });

  it('«Volver» regresa a la lista sin enviar nada', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
    expect(guardados()).toEqual([]);
  });
});

describe('CA-19 · guardar un producto nuevo', () => {
  it('sin código: lo envía sin `codigo` ni `edicion`, y muestra el detalle', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    await guardar();
    expect(guardados()).toHaveLength(1);
    const id = idDe(guardados()[0]!.ruta);
    expect(id).toMatch(UUID);
    expect(cuerpo(0)).toStrictEqual({
      datos: { nombre: 'Huevo suelto', se_vende_por: 'unidad', precio: 450 },
    });
    await verGuardado(app, id);
    expect(screen.getByText('Huevo suelto')).toBeOnTheScreen();
    expect(screen.getByText('Código creado por la app')).toBeOnTheScreen();
  });

  it('después, «Volver» no regresa al formulario y la lista ya lo tiene', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    await guardar();
    await verGuardado(app, idDe(guardados()[0]!.ruta));
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
    expect(screen.queryByLabelText('Precio de venta')).toBeNull();
    // El aviso es solo al llegar de guardar.
    await fireEvent.press(await tarjeta('Huevo suelto'));
    await tocable('Editar producto');
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
  });

  it('con código y por kilo', async () => {
    const app = await abrirNuevo(servidor, [PAPA]);
    await llenar({ codigo: '775 1271-021975', nombre: 'Camote', forma: 'Por kilo', precio: '2,8' });
    await guardar();
    expect(String(datos(0).codigo).replace(/[ -]/g, '')).toBe('7751271021975');
    expect(datos(0)).toMatchObject({ nombre: 'Camote', se_vende_por: 'kilo', precio: 280 });
    await verGuardado(app, idDe(guardados()[0]!.ruta));
    expect(screen.getByText('Se vende por kilo')).toBeOnTheScreen();
    expect(screen.getByText('7751271021975')).toBeOnTheScreen();
  });

  it.each([
    ['4,5', 450],
    ['S/ 4.50', 450],
    ['4.35', 435],
    ['0.05', 5],
    ['99999.99', 9999999],
  ])('el precio «%s» se envía como %i céntimos', async (precio, centimos) => {
    await abrirNuevo(servidor);
    await llenar({ precio });
    await guardar();
    expect(datos(0).precio).toBe(centimos);
  });

  it.each([
    ['', 'Escribe el precio.'],
    ['S/', 'Escribe el precio.'],
    ['0', 'El precio debe ser de S/ 0.01 o más.'],
    ['100000', 'El precio más alto es S/ 99999.99.'],
    ['4.505', 'Escribe el precio así: 4.50'],
    ['1,500', 'Escribe el precio así: 4.50'],
    ['-4', 'Escribe el precio así: 4.50'],
  ])('con el precio «%s» avisa sin enviar ni borrar', async (precio, aviso) => {
    await abrirNuevo(servidor);
    await llenar({ precio });
    await guardar();
    expect(screen.getByText(aviso)).toBeOnTheScreen();
    expect(avisos()).toContain(aviso);
    await verLoEscrito({ precio });
    expect(guardados()).toEqual([]);
  });

  it('la tecla «atrás» del celular no saca a mitad de un guardado, y después sí', async () => {
    const oyentes = new Set<Parameters<typeof BackHandler.addEventListener>[1]>();
    jest.spyOn(BackHandler, 'addEventListener').mockImplementation((_, oyente) => {
      oyentes.add(oyente);
      return { remove: () => void oyentes.delete(oyente) };
    });
    const app = await abrirNuevo(servidor);
    await llenar();
    const antes = oyentes.size;
    const soltar = servidor.retener('guardar_producto_dueno');
    await guardar();
    // La última en suscribirse contesta primero: `true` es «ya la atendí, no salgas».
    expect(([...oyentes].at(-1) as () => boolean)()).toBe(true);
    expect(oyentes.size).toBe(antes + 1);
    expect(app.getPathname()).toBe('/producto/nuevo');

    soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
    await screen.findByText(MENSAJE.noDisponible);
    expect(oyentes.size).toBe(antes);
  });

  it('al corregir la casilla, el aviso se va sin tener que guardar', async () => {
    await abrirNuevo(servidor);
    await llenar({ precio: '4.505' });
    await guardar();
    expect(avisos()).toEqual(['Escribe el precio así: 4.50']);
    await llenar({ precio: '4.50' });
    expect(avisos()).toEqual([]);

    servidor.responder(
      'guardar_producto_dueno',
      error(422, 'nombre_de_producto_invalido', MENSAJE.nombreDeProductoInvalido),
    );
    await guardar();
    await screen.findByText(MENSAJE.nombreDeProductoInvalido);
    await llenar({ nombre: 'Huevo suelto' });
    expect(avisos()).toEqual([]);
  });

  it.each<[string, Respuesta, string, Llenado]>([
    ['sin conexión', 'sin_conexion', TEXTO.sinRespuesta, {}],
    ['con una respuesta rara', { status: 200, texto: '<html></html>' }, TEXTO.sinRespuesta, {}],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible, {}],
    [
      'con un código incompleto',
      error(422, 'codigo_invalido', MENSAJE.codigoInvalido),
      MENSAJE.codigoInvalido,
      { codigo: '7751271021970' },
    ],
    [
      'con un código de otra tienda',
      error(422, 'codigo_de_otra_tienda', MENSAJE.codigoDeOtraTienda),
      MENSAJE.codigoDeOtraTienda,
      { codigo: '2000000000015' },
    ],
    [
      'sin nombre',
      error(422, 'nombre_de_producto_invalido', MENSAJE.nombreDeProductoInvalido),
      MENSAJE.nombreDeProductoInvalido,
      { nombre: '' },
    ],
    [
      'con un precio que el servidor no acepta',
      error(422, 'precio_invalido', MENSAJE.precioInvalido),
      MENSAJE.precioInvalido,
      {},
    ],
  ])('%s: avisa y conserva lo escrito', async (_, respuesta, aviso, llenado) => {
    await abrirNuevo(servidor);
    servidor.responder('guardar_producto_dueno', respuesta);
    await llenar({ ...llenado, forma: 'Por kilo' });
    await guardar();
    expect(await screen.findByText(aviso)).toBeOnTheScreen();
    expect(avisos()).toContain(aviso);
    await verLoEscrito({ ...llenado, forma: 'Por kilo' });
    expect(await elegida('Por kilo')).toBe(true);
    expect(await boton()).toBeEnabled();
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
  });

  it.each<[string, Respuesta]>([
    ['sin conexión', 'sin_conexion'],
    ['un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('tras %s, reintentar usa el mismo identificador', async (_, respuesta) => {
    const app = await abrirNuevo(servidor);
    servidor.responder('guardar_producto_dueno', respuesta);
    await llenar();
    await guardar();
    await guardar();
    expect(guardados()).toHaveLength(2);
    expect(guardados()[1]!.ruta).toBe(guardados()[0]!.ruta);
    expect(cuerpo(1)).toStrictEqual(cuerpo(0));
    await verGuardado(app, idDe(guardados()[0]!.ruta));
  });

  it('si no contesta en 10 segundos lo dice, y reintenta igual', async () => {
    await abrirNuevo(servidor);
    servidor.responder('guardar_producto_dueno', 'colgado');
    await llenar();
    await guardar();
    await avanzar(9000);
    expect(screen.queryByText(TEXTO.sinRespuesta)).toBeNull();
    await avanzar(1500);
    expect(screen.getByText(TEXTO.sinRespuesta)).toBeOnTheScreen();
    await verLoEscrito();
    await guardar();
    expect(guardados()[1]!.ruta).toBe(guardados()[0]!.ruta);
  });

  it('dos productos seguidos llevan identificadores distintos', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    await guardar();
    await verGuardado(app, idDe(guardados()[0]!.ruta));
    await tocar('Volver');
    await tocar('Producto nuevo');
    await verLoEscrito({ nombre: '', precio: '' });
    await llenar({ nombre: 'Otro inventado' });
    await guardar();
    expect(guardados()).toHaveLength(2);
    expect(guardados()[1]!.ruta).not.toBe(guardados()[0]!.ruta);
  });

  it('tocar dos veces envía uno solo', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('guardar_producto_dueno');
    await llenar();
    const el = await boton();
    await fireEvent.press(el);
    await fireEvent.press(el);
    await avanzar(1000);
    await fireEvent.press(await boton());
    await avanzar(1000);
    expect(guardados()).toHaveLength(1);
    soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
    await avanzar(300);
    expect(guardados()).toHaveLength(1);
  });

  // La respuesta se perdió, pero el servidor sí guardó.
  async function guardadoSinRespuesta() {
    const app = await abrirNuevo(servidor);
    servidor.responder('guardar_producto_dueno', 'sin_conexion');
    await llenar({ codigo: NUEVO });
    await guardar();
    const id = idDe(guardados()[0]!.ruta);
    servidor.otroCelular({
      id,
      codigo: NUEVO,
      nombre: 'Huevo suelto',
      se_vende_por: 'unidad',
      precio: 450,
    });
    // Ya bajó al celular.
    await avanzar(31_000);
    return { app, id };
  }

  it('tras perderse la respuesta, el propio producto no cuenta como repetido', async () => {
    const { app, id } = await guardadoSinRespuesta();
    await salirDeCasilla('Código de barras');
    expect(screen.queryByText(otroAviso)).toBeNull();
    await guardar();
    expect(guardados()[1]!.ruta).toBe(guardados()[0]!.ruta);
    await verGuardado(app, id);
  });

  it('tras perderse la respuesta, corregir el precio no crea otro producto', async () => {
    const { app, id } = await guardadoSinRespuesta();
    await escribir('Precio de venta', '4.80');
    await guardar();
    expect(await screen.findByText(MENSAJE.productoCambiado)).toBeOnTheScreen();
    expect(
      screen.getByText('Ahora está así: Huevo suelto, por unidad, S/ 4.50, sin contar.'),
    ).toBeOnTheScreen();
    await guardar();
    expect(guardados()).toHaveLength(3);
    expect(new Set(guardados().map((p) => p.ruta)).size).toBe(1);
    expect(datos(2)).toMatchObject({ precio: 480, edicion: 1 });
    await verGuardado(app, id);
    expect(screen.getByText(/S\/ 4\.80/)).toBeOnTheScreen();
  });
});

describe('CA-19 · código repetido', () => {
  const AVISO = 'Ese código ya es de «Leche Gloria 400 g».';
  const LLENO = { codigo: GLORIA.codigo, nombre: 'Huevo suelto', precio: '4.50' };

  it.each([
    [GLORIA.codigo, AVISO],
    ['036000291452', 'Ese código ya es de «Piña en almíbar».'],
  ])('si el celular lo sabe, lo dice al salir de la casilla (%s)', async (codigo, aviso) => {
    await abrirNuevo(servidor, DE_LA_TABLA);
    await escribir('Código de barras', codigo);
    await salirDeCasilla('Código de barras');
    expect(await screen.findByText(aviso)).toBeOnTheScreen();
    await tocable('Ver ese producto');
    expect(guardados()).toEqual([]);
    // Al poner otro código, el aviso se va.
    await escribir('Código de barras', NUEVO);
    await salirDeCasilla('Código de barras');
    expect(screen.queryByText(otroAviso)).toBeNull();
    expect(screen.queryByRole('button', { name: 'Ver ese producto' })).toBeNull();
  });

  it('«Ver ese producto» lo abre, y al volver sigue lo escrito', async () => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar(LLENO);
    await salirDeCasilla('Código de barras');
    await tocar('Ver ese producto');
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${GLORIA.id}`);
    await tocar('Volver');
    await verLoEscrito(LLENO);
  });

  it('si el celular no lo sabía, lo dice al guardar y deja verlo', async () => {
    const app = await abrirNuevo(servidor, [PAPA]);
    servidor.otroCelular({ ...GLORIA });
    await llenar(LLENO);
    await guardar();
    expect(await screen.findByText(AVISO)).toBeOnTheScreen();
    expect(avisos().join()).toContain(AVISO);
    await verLoEscrito(LLENO);
    await tocar('Ver ese producto');
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${GLORIA.id}`);
    expect(screen.getByText(GLORIA.nombre)).toBeOnTheScreen();
  });

  it('con un 409 se muestra el producto que manda el servidor', async () => {
    await abrirNuevo(servidor, [PAPA]);
    servidor.responder(
      'guardar_producto_dueno',
      choque('codigo_repetido', { ...GLORIA, nombre: 'Leche de otro celular' }),
    );
    await llenar(LLENO);
    await guardar();
    expect(
      await screen.findByText('Ese código ya es de «Leche de otro celular».'),
    ).toBeOnTheScreen();
  });
});

describe('CA-19 · sin internet', () => {
  async function sinInternet() {
    const app = await abrirNuevo(servidor);
    await tocar('Volver');
    await reabrirSinInternet(servidor);
    await tocar('Producto nuevo');
    await campo('Código de barras');
    await avanzar(500);
    return app;
  }

  it('lo dice antes de tocar nada y el botón está apagado', async () => {
    await sinInternet();
    expect(screen.getByText(TEXTO.necesitaInternet)).toBeOnTheScreen();
    expect(await boton()).toBeDisabled();
    await llenar();
    await guardar();
    expect(guardados()).toEqual([]);
    await verLoEscrito();
  });

  it('con internet no pregunta cada 5 segundos: no gasta datos sin motivo', async () => {
    await abrirNuevo(servidor);
    const antes = servidor.de('listar_productos').length;
    await avanzar(25_000);
    expect(servidor.de('listar_productos')).toHaveLength(antes);
  });

  it('se habilita solo al volver internet', async () => {
    await sinInternet();
    await llenar();
    await avanzar(12_000);
    expect(await boton()).toBeDisabled();
    servidor.cortado = false;
    await avanzar(5500);
    expect(screen.queryByText(TEXTO.necesitaInternet)).toBeNull();
    expect(await boton()).toBeEnabled();
    await verLoEscrito();
    await guardar();
    expect(guardados()).toHaveLength(1);
  });

  it('si se cortó antes de abrir el formulario, también lo dice', async () => {
    const app = await abrirEscaner(servidor);
    await tocar('Volver');
    servidor.cortado = true;
    await tocar('Producto nuevo');
    await avanzar(5500);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(screen.getByText(TEXTO.necesitaInternet)).toBeOnTheScreen();
    expect(await boton()).toBeDisabled();
  });

  it('con internet no lo dice', async () => {
    await abrirNuevo(servidor);
    await avanzar(6000);
    expect(screen.queryByText(TEXTO.necesitaInternet)).toBeNull();
    expect(await boton()).toBeEnabled();
  });
});

describe('CA-19 · editar', () => {
  const PUESTO = { codigo: GLORIA.codigo, nombre: GLORIA.nombre, precio: '4.50' };

  it('empieza con lo guardado', async () => {
    await abrirEdicion(servidor, GLORIA);
    expect(screen.getByText('Editar producto')).toBeOnTheScreen();
    await verLoEscrito(PUESTO);
    expect(await elegida('Por unidad')).toBe(true);
  });

  it('uno por kilo empieza por kilo', async () => {
    await abrirEdicion(servidor, PAPA);
    expect(await escrito('Precio del kilo')).toBe('3.50');
    expect(await elegida('Por kilo')).toBe(true);
    expect(screen.queryByLabelText('Precio de venta')).toBeNull();
  });

  it('guarda con su `edicion`, lo dice en el detalle y la lista queda al día', async () => {
    const app = await abrirEdicion(servidor, GLORIA);
    await escribir('Precio de venta', '4.80');
    await guardar();
    expect(guardados()[0]!.ruta).toBe(`/v1/dueno/productos/${GLORIA.id}`);
    expect(cuerpo(0)).toStrictEqual({
      datos: {
        codigo: GLORIA.codigo,
        nombre: GLORIA.nombre,
        se_vende_por: 'unidad',
        precio: 480,
        edicion: 1,
      },
    });
    await verGuardado(app, GLORIA.id);
    expect(screen.getByText(/S\/ 4\.80/)).toBeOnTheScreen();
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
    expect(screen.getByText('S/ 4.80')).toBeOnTheScreen();
  });

  it('guardar sin cambiar nada también vuelve al detalle', async () => {
    const app = await abrirEdicion(servidor, GLORIA);
    await guardar();
    await verGuardado(app, GLORIA.id);
  });

  it('su propio código no cuenta como repetido', async () => {
    await abrirEdicion(servidor, FRANCES);
    await salirDeCasilla('Código de barras');
    expect(screen.queryByText(otroAviso)).toBeNull();
    await escribir('Nombre', 'Pan de molde');
    await guardar();
    expect(datos(0)).toMatchObject({ nombre: 'Pan de molde', edicion: 1 });
    await screen.findByText(TEXTO.guardado);
  });

  it('el código de otro producto se avisa al salir de la casilla', async () => {
    await abrirEdicion(servidor, GLORIA, [GLORIA, PINA]);
    await escribir('Código de barras', PINA.codigo);
    await salirDeCasilla('Código de barras');
    expect(await screen.findByText('Ese código ya es de «Piña en almíbar».')).toBeOnTheScreen();
  });

  it('cambiado por otro celular: muestra cómo quedó y un segundo toque guarda lo escrito', async () => {
    const app = await abrirEdicion(servidor, GLORIA);
    await escribir('Precio de venta', '5.00');
    servidor.otroCelular({ id: GLORIA.id, precio: 480 });
    // La bajada de cada 30 segundos no pisa lo escrito ni oculta el choque.
    await avanzar(31_000);
    await verLoEscrito({ ...PUESTO, precio: '5.00' });
    await guardar();
    expect(await screen.findByText(MENSAJE.productoCambiado)).toBeOnTheScreen();
    expect(
      screen.getByText('Ahora está así: Leche Gloria 400 g, por unidad, S/ 4.80.'),
    ).toBeOnTheScreen();
    expect(datos(0)).toMatchObject({ precio: 500, edicion: 1 });
    await verLoEscrito({ ...PUESTO, precio: '5.00' });
    await guardar();
    expect(datos(1)).toMatchObject({ precio: 500, edicion: 2 });
    await verGuardado(app, GLORIA.id);
    expect(screen.getByText(/S\/ 5\.00/)).toBeOnTheScreen();
  });

  it('si ya no existe lo dice y conserva lo escrito', async () => {
    await abrirEdicion(servidor, GLORIA);
    servidor.responder(
      'guardar_producto_dueno',
      error(404, 'producto_no_existe', MENSAJE.productoNoExiste),
    );
    await escribir('Nombre', 'Leche corregida');
    await guardar();
    expect(await screen.findByText(MENSAJE.productoNoExiste)).toBeOnTheScreen();
    await verLoEscrito({ ...PUESTO, nombre: 'Leche corregida' });
  });

  it('con la sesión cerrada va al ingreso', async () => {
    await abrirEdicion(servidor, GLORIA);
    servidor.responder(
      'guardar_producto_dueno',
      error(401, 'sesion_cerrada', MENSAJE.sesionCerrada),
    );
    await guardar();
    expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    await campo('Tu PIN');
    expect(almacen.has('sesion')).toBe(false);
  });
});

describe('CA-19 · «Escanear código»', () => {
  async function aEscanear() {
    await tocar('Escanear código');
    await tocable('Escribir el número');
  }

  async function volvioCon(codigo: string, lleno: Llenado) {
    await avanzar(500);
    expect(camaraEncendida()).toBe(false);
    await verLoEscrito({ ...lleno, codigo });
  }

  const LLENO = { nombre: 'Huevo suelto', precio: '4.50' };

  it('el primer código válido vuelve puesto, sin borrar lo demás', async () => {
    const app = await abrirNuevo(servidor);
    await llenar({ forma: 'Por kilo' });
    await aEscanear();
    await enfocar('7751271021970');
    await avanzar(300);
    expect(camaraEncendida()).toBe(true);
    await enfocar(NUEVO, 'ean13', 50);
    await volvioCon(NUEVO, { ...LLENO, forma: 'Por kilo' });
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(await elegida('Por kilo')).toBe(true);
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
  });

  it('50 lecturas sueltas vuelven una sola vez', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    await aEscanear();
    for (let i = 0; i < 50; i += 1) await enfocar(NUEVO);
    await volvioCon(NUEVO, LLENO);
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('un código ya usado vuelve puesto y lo dice, sin mostrar tarjeta', async () => {
    const app = await abrirNuevo(servidor, DE_LA_TABLA);
    await llenar();
    await aEscanear();
    await enfocar('036000291452', 'upc_a');
    await avanzar(500);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(String(await escrito('Código de barras'))).toMatch(/^0?036000291452$/);
    expect(await screen.findByText('Ese código ya es de «Piña en almíbar».')).toBeOnTheScreen();
  });

  it('escribir el número también vuelve con él', async () => {
    await abrirNuevo(servidor);
    await llenar();
    await aEscanear();
    await tocar('Escribir el número');
    await escribir('Número del código', NUEVO);
    await tocar('Buscar');
    await volvioCon(NUEVO, LLENO);
  });

  it('«Volver» sin leer deja el formulario como estaba', async () => {
    await abrirNuevo(servidor);
    await llenar({ codigo: GLORIA.codigo + '1' });
    await aEscanear();
    await tocar('Volver');
    await verLoEscrito({ ...LLENO, codigo: GLORIA.codigo + '1' });
  });

  it('desde la edición también vuelve con el código', async () => {
    const app = await abrirEdicion(servidor, GLORIA);
    await aEscanear();
    await enfocar(NUEVO);
    await volvioCon(NUEVO, { nombre: GLORIA.nombre, precio: '4.50' });
    expect(app.getPathname()).toBe(`/editar/${GLORIA.id}`);
    await guardar();
    expect(datos(0)).toMatchObject({ codigo: NUEVO, edicion: 1 });
  });

  it.each(['con lectura', 'sin lectura'])(
    'después (%s), el escáner de la barra vuelve a mostrar tarjetas',
    async (como) => {
      const app = await abrirNuevo(servidor);
      await aEscanear();
      if (como === 'con lectura') await enfocar(NUEVO);
      else await tocar('Volver');
      await avanzar(500);
      await tocar('Volver');
      await tocar('Escanear');
      await tocable('Escribir el número');
      expect(camara.actual).not.toBeNull();
      await enfocar(GLORIA.codigo);
      await avanzar(300);
      await tarjetaVerde(GLORIA.nombre);
      expect(app.getPathname()).toBe('/escanear');
    },
  );
});

describe('CA-19 · volver atrás a mitad de un envío', () => {
  // Quien guarda tiene que saber si se guardó: o la app no lo deja irse, o se lo dice donde esté.
  async function enviarYVolver(app: { getPathname(): string }) {
    const soltar = servidor.retener('guardar_producto_dueno');
    await guardar();
    await tocar('Volver');
    await avanzar(300);
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
    const id = idDe(guardados()[0]!.ruta);
    return {
      id,
      seFue: app.getPathname() !== '/producto/nuevo' && app.getPathname() !== `/editar/${id}`,
      async responder(respuesta: Respuesta) {
        soltar(respuesta);
        await avanzar(1000);
      },
    };
  }

  /** El servidor guarda y contesta lo guardado. */
  const guardo = (id: string, precio = 450): Respuesta => ({
    status: 201,
    cuerpo: comoDueno(
      servidor.otroCelular({
        id,
        codigo: conControl('200000000001'),
        nombre: 'Huevo suelto',
        se_vende_por: 'unidad',
        precio,
      }),
    ),
  });

  it('nuevo: si se guardó, lo dice y está en la lista', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    const envio = await enviarYVolver(app);
    await envio.responder(guardo(envio.id));
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    if (app.getPathname() !== '/productos') await tocar('Productos');
    await tocable('Producto nuevo');
    await tarjeta('Huevo suelto');
  });

  it.each<[string, Respuesta, RegExp]>([
    ['no hubo respuesta', 'sin_conexion', /conexión/i],
    [
      'el servidor no pudo',
      error(503, 'no_disponible', MENSAJE.noDisponible),
      /no (se )?(guard|pudimos guardar)|servidor no responde/i,
    ],
  ])('nuevo: si %s, lo dice y no dice que se guardó', async (_, respuesta, aviso) => {
    const app = await abrirNuevo(servidor);
    await llenar();
    const envio = await enviarYVolver(app);
    await envio.responder(respuesta);
    expect(avisos().join(' ')).toMatch(aviso);
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
  });

  it('editar: si se guardó, lo dice', async () => {
    const app = await abrirEdicion(servidor, GLORIA);
    await escribir('Precio de venta', '4.80');
    const envio = await enviarYVolver(app);
    const quedo = servidor.otroCelular({ id: GLORIA.id, precio: 480 });
    await envio.responder({ status: 200, cuerpo: comoDueno(quedo) });
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(screen.getByText(/S\/ 4\.80/)).toBeOnTheScreen();
  });

  it('quien no esperó ve el aviso una sola vez', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    const envio = await enviarYVolver(app);
    await envio.responder(guardo(envio.id));
    await screen.findByText(TEXTO.guardado);
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocar('Volver');
    await tocable('Ajustes');
    if (app.getPathname() !== '/productos') await tocar('Productos');
    await tocar('Escanear');
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
  });

  it('si salió de la cuenta, la que entra después no lo ve', async () => {
    const app = await abrirNuevo(servidor);
    await llenar();
    const envio = await enviarYVolver(app);
    // Si la app no la deja irse, no puede salir de la cuenta a medias.
    if (!envio.seFue) return;
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocar('Salir');
    await tocable('Empezar');
    await envio.responder({
      status: 201,
      cuerpo: comoDueno(unProducto(9, { id: envio.id, nombre: 'Ajeno' })),
    });
    servidor.productos = [PAPA];
    await screen.unmount();
    await abrirApp();
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await irALaLista();
    await screen.findByText(PAPA.nombre);
    expect(screen.queryByText('Ajeno')).toBeNull();
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
    expect(nombresTocables()).toContain('Inicio');
  });
});
