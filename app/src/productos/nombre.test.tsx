// El nombre que llega solo en «Producto nuevo» (spec 018): CA-18 a CA-21. Textos y reglas de
// contrato/valores.md, «Cuándo lo pide la app» y «Textos en la app».
import { fireEvent, screen } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import {
  almacen,
  avanzar,
  avisos,
  BODEGA,
  demora,
  error,
  escribir,
  escrito,
  guardarSesion,
  letrasChicas,
  llenarIngreso,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  type Respuesta,
  TOKEN,
  tocable,
  tocablesChicos,
  tocar,
} from '../acceso/tests/apoyo';
import { enfocar } from '../tests/expo-camera';
import { conControl, DE_LA_TABLA, FRANCES, GLORIA, unProducto } from './tests/datos';
import {
  abrirDetalle,
  abrirEdicion,
  abrirEscaner,
  abrirNuevo,
  contrasteBajo,
  reabrirSinInternet,
  salirDeCasilla,
} from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let registrado: unknown[][];
beforeEach(() => {
  servidor = prepararCelular();
  registrado = [];
  for (const metodo of ['warn', 'error'] as const) {
    jest.spyOn(console, metodo).mockImplementation((...a) => void registrado.push(a));
  }
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(registrado).toEqual([]);
  jest.restoreAllMocks();
});

const A = '7750182002837';
const B = '7750182002844';
const LECHE_DE_FUERA = 'Leche evaporada Vaquita 400 g';
const BUSCANDO = 'Buscando el nombre…';
const NO_ESTA = 'No encontramos el nombre. Escríbelo.';
const DE_DONDE = 'Lo encontramos en Open Food Facts. Revísalo y corrígelo si hace falta.';

const llega = (nombre: string | null): Respuesta => ({ status: 200, cuerpo: { nombre } });
const responder = (...nombres: (string | null)[]) =>
  servidor.responder('buscar_nombre', ...nombres.map(llega));
const pedidos = () =>
  servidor.de('buscar_nombre').map((p) => p.ruta.replace('/v1/nombres/', ''));
const nombre = () => escrito('Nombre');
const enlace = () => screen.queryByRole('link', { name: DE_DONDE });
/** Lo que se dice bajo «Nombre»: a lo más una cosa. */
const nota = () =>
  [
    screen.queryByText(BUSCANDO) && 'buscando',
    screen.queryByText(NO_ESTA) && 'no está',
    enlace() && 'de dónde',
  ].filter(Boolean);

/** Lo escribe a mano y sale de la casilla. */
async function codigo(texto: string) {
  await escribir('Código de barras', texto);
  await salirDeCasilla('Código de barras');
  await avanzar(300);
}

/** Como `codigo`, sin dejar pasar el tiempo: para contar los 5 segundos. */
async function codigoEnElActo(texto: string) {
  await escribir('Código de barras', texto);
  await salirDeCasilla('Código de barras');
  await avanzar(0);
}

async function escanearEnElFormulario(leido: string) {
  await tocar('Escanear código');
  await tocable('Escribir el número');
  await enfocar(leido);
  await avanzar(500);
}

describe('CA-19 · cuándo llega solo', () => {
  it('escrito a mano: al salir de la casilla, no antes', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await escribir('Código de barras', A);
    await avanzar(10_000);
    expect(pedidos()).toEqual([]);
    expect(nota()).toEqual([]);
    await salirDeCasilla('Código de barras');
    await avanzar(300);
    expect(pedidos()).toEqual([A]);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
    expect(nota()).toEqual(['de dónde']);
  });

  it('las primeras 8 cifras de uno de 13 parecen un código: no se pide hasta salir', async () => {
    const ocho = conControl('7750182');
    const trece = conControl(`${ocho}0000`);
    await abrirNuevo(servidor);
    for (let i = 1; i <= trece.length; i += 1) {
      await escribir('Código de barras', trece.slice(0, i));
      await avanzar(100);
    }
    expect(pedidos()).toEqual([]);
    await salirDeCasilla('Código de barras');
    await avanzar(300);
    expect(pedidos()).toEqual([trece]);
  });

  it('escaneado desde el formulario: enseguida, sin salir de ninguna casilla', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await escanearEnElFormulario(A);
    expect(pedidos()).toEqual([A]);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
  });

  it('traído de «Escanear» con «Crear producto»: enseguida', async () => {
    await abrirEscaner(servidor);
    responder(LECHE_DE_FUERA);
    await enfocar(A);
    await avanzar(500);
    await tocar('Crear producto');
    await avanzar(500);
    expect(pedidos()).toEqual([A]);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
    expect(nota()).toEqual(['de dónde']);
  });

  it('al escanear otro código, el nombre que llegó solo se cambia por el del nuevo', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA, null);
    await escanearEnElFormulario(A);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
    await escanearEnElFormulario(B);
    expect(pedidos()).toEqual([A, B]);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual(['no está']);
  });

  it('mientras busca lo dice, y al llegar lo quita', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    expect(nota()).toEqual(['buscando']);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(300);
    expect(nota()).toEqual(['de dónde']);
  });

  it('con espacios, guiones o de 12 cifras: pide el código como se guarda', async () => {
    await abrirNuevo(servidor);
    await codigo('775-0182 002837');
    const upc = conControl('01234567890');
    expect(upc).toHaveLength(12);
    await codigo(upc);
    expect(pedidos()).toEqual([A, `0${upc}`]);
  });

  it('el pedido no lleva nada más que el código', async () => {
    await abrirNuevo(servidor);
    const cabeceras: [string, string][][] = [];
    const deAntes = globalThis.fetch;
    jest.spyOn(globalThis, 'fetch').mockImplementation((entrada, opciones) => {
      const pedido = entrada as Request;
      if (pedido.url.includes('/nombres/')) cabeceras.push([...pedido.headers]);
      return deAntes(entrada, opciones);
    });
    await escribir('Precio de venta', '4.50');
    await codigo(A);
    const [pedido] = servidor.de('buscar_nombre');
    expect(pedido!.metodo).toBe('GET');
    expect(pedido!.url).toMatch(new RegExp(`^https?://[^/?]+/v1/nombres/${A}$`));
    expect(pedido!.texto).toBe('');
    expect(cabeceras).toEqual([[['authorization', `Bearer ${TOKEN}`]]]);
    expect(JSON.stringify([pedido, cabeceras])).not.toContain(BODEGA.nombre);
  });

  it.each([
    ['de la tienda (empieza en 2)', conControl('200000000001')],
    ['de otro producto del celular', GLORIA.codigo],
    ['de otro producto de 8 cifras', '96385074'],
    ['mal escrito', '7750182002838'],
    ['a medio escribir', '775018200'],
    ['con letras', '77501820028AB'],
    ['vacío', ''],
  ])('un código %s no pide nada', async (_, texto) => {
    await abrirNuevo(servidor, DE_LA_TABLA);
    await codigo(texto);
    await avanzar(6000);
    expect(pedidos()).toEqual([]);
    expect(nota()).toEqual([]);
    expect(await nombre()).toBe('');
  });

  it.each(['Mi leche', 'x'])('con «%s» ya en el nombre no pide nada', async (ya) => {
    await abrirNuevo(servidor);
    await escribir('Nombre', ya);
    await codigo(A);
    await escanearEnElFormulario(B);
    expect(pedidos()).toEqual([]);
    expect(await nombre()).toBe(ya);
    expect(nota()).toEqual([]);
  });

  it('al editar un producto no pide nada', async () => {
    await abrirEdicion(servidor, GLORIA);
    await escribir('Nombre', '');
    await codigo(A);
    expect(pedidos()).toEqual([]);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual([]);
  });

  it('una vez por código, aunque se salga otra vez de la casilla o se vuelva a él', async () => {
    await abrirNuevo(servidor);
    responder(null, 'Galletas de soda');
    await codigo(A);
    await salirDeCasilla('Código de barras');
    await avanzar(300);
    expect(pedidos()).toEqual([A]);
    expect(nota()).toEqual(['no está']);
    await codigo(B);
    expect(await nombre()).toBe('Galletas de soda');
    await codigo(A);
    expect(pedidos()).toEqual([A, B]);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual(['no está']);
  });

  it('al cambiar el código, un nombre que llegó solo y nadie tocó se borra', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    const soltar = servidor.retener('buscar_nombre');
    await escribir('Código de barras', B);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual([]);
    await salirDeCasilla('Código de barras');
    await avanzar(300);
    soltar(llega('Galletas de soda'));
    await avanzar(300);
    expect(await nombre()).toBe('Galletas de soda');
  });

  it('los mismos números con un espacio son el mismo código: el nombre sigue', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    await codigo('775018 2002837');
    expect(await nombre()).toBe(LECHE_DE_FUERA);
    expect(nota()).toEqual(['de dónde']);
    expect(pedidos()).toEqual([A]);
  });

  it('si la persona lo tocó, al cambiar el código se queda, ya sin la nota', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    await escribir('Nombre', 'Leche evaporada grande');
    expect(nota()).toEqual(['de dónde']);
    await codigo(B);
    expect(await nombre()).toBe('Leche evaporada grande');
    expect(nota()).toEqual([]);
    expect(pedidos()).toEqual([A]);
  });

  it('al vaciar la casilla se quita la nota y no vuelve a ponerse solo', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    await escribir('Nombre', '');
    await avanzar(300);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual([]);
    await salirDeCasilla('Código de barras');
    await escribir('Nombre', 'Otro');
    expect(nota()).toEqual([]);
    expect(await nombre()).toBe('Otro');
    expect(pedidos()).toEqual([A]);
  });

  it.each<[string, Respuesta]>([
    ['null', llega(null)],
    ['un nombre vacío', llega('')],
    ['401', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada)],
    ['422', error(422, 'codigo_invalido', MENSAJE.codigoInvalido)],
    ['503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['sin conexión', 'sin_conexion'],
    ['algo que no es del contrato', { status: 200, cuerpo: { nombre: 7 } }],
    ['una página', { status: 200, texto: '<html></html>' }],
  ])('si contesta %s, vale como no encontrado', async (_, respuesta) => {
    const app = await abrirNuevo(servidor);
    servidor.responder('buscar_nombre', respuesta);
    await codigo(A);
    expect(nota()).toEqual(['no está']);
    expect(await nombre()).toBe('');
    expect(avisos()).toEqual([]);
    expect(app.getPathname()).toBe('/producto/nuevo');
    await escribir('Nombre', 'Leche');
    expect(nota()).toEqual([]);
  });

  it('«Buscando…» se quita al escribir un nombre', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Nombre', 'M');
    expect(nota()).toEqual([]);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(300);
    expect(await nombre()).toBe('M');
  });
});

describe('CA-19 · un nombre que llega tarde', () => {
  it('con otro código ya puesto y contestado: se ignora', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    responder('Galletas de soda');
    await codigo(B);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    expect(await nombre()).toBe('Galletas de soda');
    expect(pedidos()).toEqual([A, B]);
  });

  it('con el código a medio cambiar: se ignora', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Código de barras', '77501');
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual([]);
  });

  it('con la casilla llena: se ignora, también si después se vacía', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Nombre', 'Mi leche');
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    expect(await nombre()).toBe('Mi leche');
    expect(nota()).toEqual([]);
    await escribir('Nombre', '');
    await avanzar(500);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual([]);
  });

  it('a los 4.999 segundos todavía vale', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigoEnElActo(A);
    expect(pedidos()).toEqual([A]);
    await avanzar(4999);
    expect(nota()).toEqual(['buscando']);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(0);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
  });

  it('a los 5 segundos la app deja de esperar, y lo que llegue no se usa', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigoEnElActo(A);
    await avanzar(4999);
    expect(nota()).toEqual(['buscando']);
    await avanzar(1);
    expect(nota()).toEqual(['no está']);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(1000);
    expect(await nombre()).toBe('');
    expect(nota()).toEqual(['no está']);
    expect(pedidos()).toEqual([A]);
  });

  it('«Guardar» mientras busca no espera', async () => {
    const app = await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Precio de venta', '4.50');
    servidor.responder(
      'guardar_producto_dueno',
      error(422, 'nombre_de_producto_invalido', MENSAJE.nombreDeProductoInvalido),
    );
    await tocar('Guardar producto');
    await avanzar(300);
    expect(servidor.de('guardar_producto_dueno')).toHaveLength(1);
    expect(avisos()).toEqual([MENSAJE.nombreDeProductoInvalido]);
    expect(app.getPathname()).toBe('/producto/nuevo');
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(300);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
  });

  it('tras guardar: no cambia nada', async () => {
    const app = await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Nombre', 'Leche escrita a mano');
    await escribir('Precio de venta', '4.50');
    await tocar('Guardar producto');
    await avanzar(500);
    expect(app.getPathname()).toMatch(/^\/producto\/00000000-/);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    expect(screen.getByRole('header', { name: 'Leche escrita a mano' })).toBeOnTheScreen();
    expect(screen.queryByText(LECHE_DE_FUERA)).toBeNull();
    expect(servidor.de('guardar_producto_dueno')).toHaveLength(1);
  });

  it('tras salir de la pantalla: no pasa nada, y el siguiente empieza vacío', async () => {
    const app = await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await tocar('Volver');
    await avanzar(300);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    expect(app.getPathname()).toBe('/productos');
    await tocar('Producto nuevo');
    await avanzar(300);
    expect([await escrito('Código de barras'), await nombre()]).toEqual(['', '']);
    expect(nota()).toEqual([]);
  });

  it('tras cerrar sesión y entrar otra persona: no le llega nada', async () => {
    const app = await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await tocar('Volver');
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocar('Salir');
    await avanzar(500);
    expect(app.getPathname()).toBe('/');
    await tocar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await avanzar(500);
    expect(almacen.get('sesion')).toContain(OTRO_TOKEN);
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(500);
    await tocar('Productos');
    await tocar('Producto nuevo');
    await avanzar(300);
    expect([await escrito('Código de barras'), await nombre()]).toEqual(['', '']);
    expect(pedidos()).toEqual([A]);
  });
});

describe('CA-20 · de dónde viene', () => {
  it('es un enlace a ese producto en Open Food Facts, y sigue al código', async () => {
    const abrir = jest.spyOn(Linking, 'openURL').mockResolvedValue(undefined);
    abrir.mockClear();
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA, 'Galletas de soda');
    await codigo(A);
    await fireEvent.press(enlace()!);
    await codigo(B);
    await fireEvent.press(enlace()!);
    expect(abrir.mock.calls).toEqual([
      ['https://world.openfoodfacts.org/product/7750182002837'],
      ['https://world.openfoodfacts.org/product/7750182002844'],
    ]);
  });

  it('si el celular no puede abrirlo, no pasa nada', async () => {
    jest.spyOn(Linking, 'openURL').mockRejectedValue(new Error('sin navegador'));
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    await fireEvent.press(enlace()!);
    await avanzar(300);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
  });

  it('con la nota: 48, letra 14 y contraste', async () => {
    await abrirNuevo(servidor);
    responder(LECHE_DE_FUERA);
    await codigo(A);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(contrasteBajo()).toEqual([]);
  });
});

describe('CA-21 · con «Nombres automáticos» apagado', () => {
  /** De a poco: React dibuja al salir de cada `act`, y recién ahí se pide lo que sigue. */
  const aRatos = async () => {
    for (let i = 0; i < 12; i += 1) await avanzar(2500);
  };
  const apagar = () => almacen.set('preferencias', '{"nombres":false,"tamano":"a4"}');

  it('no sale ningún pedido, ni escrito ni escaneado, y no se dice nada', async () => {
    apagar();
    await abrirNuevo(servidor);
    await codigo(A);
    await escanearEnElFormulario(B);
    await avanzar(6000);
    expect(pedidos()).toEqual([]);
    expect(nota()).toEqual([]);
  });

  it('en un celular lento, tampoco antes de leer la preferencia', async () => {
    apagar();
    await abrirEscaner(servidor);
    await enfocar(A);
    await avanzar(500);
    demora.ms = 2000;
    await tocar('Crear producto');
    await aRatos();
    expect(pedidos()).toEqual([]);
  });

  it('encendido y en un celular lento, pide una sola vez', async () => {
    await abrirEscaner(servidor);
    await enfocar(A);
    await avanzar(500);
    demora.ms = 2000;
    await tocar('Crear producto');
    await aRatos();
    expect(pedidos()).toEqual([A]);
  });
});

describe('CA-18 · sin internet, «Producto nuevo» sigue como hoy', () => {
  it('no pide ni dice nada; al volver la señal, lo pide', async () => {
    guardarSesion();
    await abrirNuevo(servidor);
    await tocar('Volver');
    await reabrirSinInternet(servidor);
    await tocar('Producto nuevo');
    await codigo(A);
    await avanzar(6000);
    expect(pedidos()).toEqual([]);
    expect(nota()).toEqual([]);
    expect(screen.getByText('Necesitas internet para guardar.')).toBeOnTheScreen();
    servidor.cortado = false;
    responder(LECHE_DE_FUERA);
    await avanzar(31_000);
    expect(pedidos()).toEqual([A]);
    expect(await nombre()).toBe(LECHE_DE_FUERA);
  });
});

describe('lo de la 017 sigue igual', () => {
  it('el mínimo y la fecha escritos siguen al llegar el nombre, y se guardan con él', async () => {
    await abrirNuevo(servidor);
    const soltar = servidor.retener('buscar_nombre');
    await codigo(A);
    await escribir('Precio de venta', '4.50');
    await escribir('¿Cuántos tienes ahora?', '8');
    await escribir('Avísame cuando queden (opcional)', '3');
    await escribir('Día', '11');
    await escribir('Mes', '3');
    await escribir('Año', '2027');
    soltar(llega(LECHE_DE_FUERA));
    await avanzar(300);
    await tocar('Guardar producto');
    await avanzar(500);
    const { datos } = servidor.de('guardar_producto_dueno')[0]!.cuerpo as unknown as {
      datos: unknown;
    };
    expect(datos).toEqual({
      codigo: A,
      nombre: LECHE_DE_FUERA,
      se_vende_por: 'unidad',
      precio: 450,
      stock: 8,
      minimo: 3,
      vence: '2027-03-11',
    });
  });

  it('en «Detalle» y en «Llegó mercadería» no se pide ningún nombre', async () => {
    await abrirDetalle(servidor, unProducto(1, { nombre: FRANCES.nombre }));
    await tocar('Llegó más');
    await avanzar(500);
    expect(screen.getByText('¿Cuánto llegó?')).toBeOnTheScreen();
    expect(pedidos()).toEqual([]);
  });
});
