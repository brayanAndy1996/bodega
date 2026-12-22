// CA-20 (spec 004): un enlace `mibodega://` con un código o un texto no lo muestra ni lo usa, en
// ninguna ruta. Las dos marcas de cada enlace son inventadas y válidas como dato: si la app las
// leyera, se verían.
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';

import {
  avanzar,
  escrito,
  expuestoEnAlgunLado,
  guardarSesion,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { DE_LA_TABLA, GLORIA } from './tests/datos';
import { abrirEn, camaraEncendida, elegida, tarjetas, TEXTO } from './tests/pantallas';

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
  servidor.productos = DE_LA_TABLA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** Un código que la bodega no tiene, un texto y una cifra. */
const CODIGO = '7750182002837';
const MARCA = 'MarcaAjena';
const CIFRA = '64646';

const CLAVES_DE_CODIGO = ['codigo', 'code', 'leido'];
const CLAVES_DE_TEXTO = [
  'texto',
  'mensaje',
  'aviso',
  'error',
  'nombre',
  'precio',
  'buscar',
  'q',
  'producto',
  'proveedor',
];
// Lo que se escribe en las hojas y en el formulario de la 005.
const CLAVES_DE_CIFRA = ['cantidad', 'hay', 'stock', 'habia', 'pagado', 'costo'];
const CONSULTA = [
  ...CLAVES_DE_CODIGO.map((c) => `${c}=${CODIGO}`),
  ...CLAVES_DE_TEXTO.map((c) => `${c}=${MARCA}`),
  ...CLAVES_DE_CIFRA.map((c) => `${c}=${CIFRA}`),
  'motivo=se_malogro',
  'guardado=si',
  'bueno=si',
  'volver=si',
  'para=formulario',
  'forma=kilo',
].join('&');

function sinRastro(app: { getPathname(): string }) {
  expect(expuestoEnAlgunLado(CODIGO)).toEqual([]);
  expect(expuestoEnAlgunLado(MARCA)).toEqual([]);
  expect(expuestoEnAlgunLado(CIFRA)).toEqual([]);
  expect(screen.queryByText(TEXTO.guardado)).toBeNull();
  expect(screen.queryByText(/^Listo\./)).toBeNull();
  for (const operacion of [
    'guardar_producto',
    'guardar_producto_dueno',
    'recibir_mercaderia_dueno',
    'recibir_mercaderia',
    'corregir_stock',
  ] as const) {
    expect(servidor.de(operacion)).toEqual([]);
  }
  for (const pedido of servidor.pedidos) {
    expect(pedido.url).not.toContain(CODIGO);
    expect(pedido.url).not.toContain(CIFRA);
    expect(JSON.stringify(pedido.cuerpo)).not.toContain(MARCA);
  }
  return app.getPathname();
}

async function abrirEnlace(ruta: string) {
  guardarSesion();
  const app = await abrirEn(ruta);
  await avanzar(1500);
  return app;
}

describe('CA-20 · un enlace ajeno', () => {
  it('a la lista: ni busca ni avisa', async () => {
    const app = await abrirEnlace(`/productos?${CONSULTA}`);
    await screen.findByText(GLORIA.nombre);
    expect(await escrito('Buscar por nombre o código')).toBe('');
    expect(sinRastro(app)).toBe('/productos');
  });

  it.each([CONSULTA, `codigo=${GLORIA.codigo}&leido=${GLORIA.codigo}`])(
    'al escáner: no muestra tarjeta ni pregunta por ese código (%#)',
    async (consulta) => {
      const app = await abrirEnlace(`/escanear?${consulta}`);
      await tocable('Escribir el número');
      expect(camaraEncendida()).toBe(true);
      expect(tarjetas(GLORIA.nombre)).toEqual([]);
      expect(screen.queryByText(TEXTO.noExiste)).toBeNull();
      expect(screen.queryByRole('button', { name: 'Crear producto' })).toBeNull();
      expect(sinRastro(app)).toBe('/escanear');
    },
  );

  it('al producto nuevo: el formulario sigue vacío', async () => {
    const app = await abrirEnlace(`/producto/nuevo?${CONSULTA}`);
    for (const casilla of [
      'Código de barras',
      'Nombre',
      'Precio de venta',
      'Te costó',
      '¿Cuántos tienes ahora?',
    ]) {
      expect(await escrito(casilla)).toBe('');
    }
    // Por unidad, aunque el enlace diga por kilo.
    expect(screen.queryByLabelText('Precio del kilo')).toBeNull();
    expect(sinRastro(app)).toBe('/producto/nuevo');
  });

  it('a editar: se ve lo guardado, no lo del enlace', async () => {
    const app = await abrirEnlace(`/editar/${GLORIA.id}?${CONSULTA}`);
    await tocable('Guardar producto');
    expect(await escrito('Código de barras')).toBe(GLORIA.codigo);
    expect(await escrito('Nombre')).toBe(GLORIA.nombre);
    expect(await escrito('Precio de venta')).toBe('4.50');
    expect(await escrito('Te costó')).toBe('');
    expect(screen.queryByLabelText('Precio del kilo')).toBeNull();
    sinRastro(app);
  });

  it('a un producto: se ve lo guardado y ningún aviso', async () => {
    const app = await abrirEnlace(`/producto/${GLORIA.id}?${CONSULTA}`);
    await screen.findByText(GLORIA.nombre);
    expect(screen.getByText(GLORIA.codigo)).toBeOnTheScreen();
    sinRastro(app);
  });

  it('a un producto que es un texto: dice que no está, sin repetirlo', async () => {
    const app = await abrirEnlace(`/producto/${MARCA}`);
    expect(await screen.findByText(TEXTO.noEncontrado)).toBeOnTheScreen();
    sinRastro(app);
  });

  it('a editar un texto o un producto que no está: no lo repite ni deja guardar', async () => {
    const app = await abrirEnlace(`/editar/${MARCA}`);
    expect(screen.queryByRole('button', { name: 'Guardar producto' })).toBeNull();
    sinRastro(app);
  });

  it('a «Llegó mercadería»: las casillas siguen vacías', async () => {
    const app = await abrirEnlace(`/llegada/${GLORIA.id}?${CONSULTA}`);
    for (const casilla of [
      '¿Cuánto llegó?',
      '¿Cuánto pagaste por todo? (opcional)',
      '¿A quién le compraste? (opcional)',
    ]) {
      expect(await escrito(casilla)).toBe('');
    }
    expect(await escrito('Precio de venta')).toBe('4.50');
    expect(sinRastro(app)).toBe(`/llegada/${GLORIA.id}`);
  });

  it('a «Corregir»: ni cantidad ni motivo', async () => {
    servidor.productos = [{ ...GLORIA, stock: 46, contado: true }];
    const app = await abrirEnlace(`/corregir/${GLORIA.id}?${CONSULTA}`);
    expect(await escrito('¿Cuánto hay de verdad?')).toBe('');
    for (const motivo of ['Conté y no coincidía', 'Se malogró o se venció']) {
      expect(await elegida(motivo)).toBe(false);
    }
    expect(sinRastro(app)).toBe(`/corregir/${GLORIA.id}`);
  });

  it.each(['llegada', 'corregir'])(
    'a /%s con un texto: dice que no está, sin repetirlo',
    async (hoja) => {
      const app = await abrirEnlace(`/${hoja}/${MARCA}`);
      expect(await screen.findByText(TEXTO.noEncontrado)).toBeOnTheScreen();
      expect(screen.queryByRole('button', { name: /^(Sumar|Guardar)/ })).toBeNull();
      sinRastro(app);
    },
  );

  it.each(['/', '/ingreso', '/registro', '/ajustes', '/cambiar-pin'])(
    'a %s: tampoco',
    async (ruta) => {
      const app = await abrirEnlace(`${ruta}?${CONSULTA}`);
      sinRastro(app);
    },
  );

  it.each([
    `/producto/nuevo`,
    `/llegada/${GLORIA.id}`,
    `/corregir/${GLORIA.id}`,
  ])('sin sesión, tampoco (%s)', async (ruta) => {
    const app = await abrirEn(`${ruta}?${CONSULTA}`);
    await avanzar(1500);
    await tocable('Empezar');
    sinRastro(app);
    expect(servidor.pedidos).toEqual([]);
  });

  it.each([
    '/escanear',
    '/producto/nuevo',
    `/producto/${GLORIA.id}`,
    `/llegada/${GLORIA.id}`,
    `/corregir/${GLORIA.id}`,
  ])(
    'con la app abierta, el enlace a %s tampoco',
    async (ruta) => {
      const app = await abrirEnlace('/productos');
      await screen.findByText(GLORIA.nombre);
      await act(() => router.push(`${ruta}?${CONSULTA}`));
      await avanzar(1500);
      expect(tarjetas(GLORIA.nombre)).toEqual([]);
      for (const casilla of screen.queryAllByLabelText(/^¿Cuánto/)) {
        expect(casilla.props.value).toBe('');
      }
      expect(sinRastro(app)).toBe(ruta);
    },
  );
});
