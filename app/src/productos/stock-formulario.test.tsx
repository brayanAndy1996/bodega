// 11c Producto nuevo y Editar producto (spec 005): CA-20, CA-18, CA-11 y CA-12 en la pantalla.
// Textos: plan.md, «Pantallas»; lo que viaja y los avisos: valores.md.
import { screen, waitFor } from 'expo-router/testing-library';
import { ScrollView } from 'react-native';

import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { AVISO_DE_CANTIDAD } from '../tests/valores-stock';
import { unProducto } from './tests/datos';
import { abrirDetalle, abrirEdicion, abrirNuevo, elegir } from './tests/pantallas';
import {
  colorDe,
  conCosto,
  cuerpoDe,
  GASEOSA,
  idDeRuta,
  PAN,
  PAPA,
  parte,
  perderRespuesta,
  ROJO,
  seLeen,
  TXT,
  VELA,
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
  // Con costo, el dueño guarda siempre por su ruta.
  expect(servidor.de('guardar_producto')).toEqual([]);
  jest.restoreAllMocks();
});

const guardados = () => servidor.de('guardar_producto_dueno');
const cuerpo = (n: number) => cuerpoDe(guardados()[n]!);

async function guardar() {
  await tocar('Guardar producto');
  await avanzar(300);
}

type Nuevo = { nombre?: string; precio?: string; costo?: string; stock?: string; kilo?: boolean };

async function llenar({ nombre = 'Huevo suelto', precio = '0.70', costo, stock, kilo }: Nuevo = {}) {
  await escribir('Nombre', nombre);
  if (kilo) await elegir('Por kilo');
  await escribir(kilo ? 'Precio del kilo' : 'Precio de venta', precio);
  if (costo !== undefined) await escribir(kilo ? 'Te costó el kilo' : 'Te costó', costo);
  if (stock !== undefined) {
    await escribir(kilo ? '¿Cuántos kilos tienes ahora?' : '¿Cuántos tienes ahora?', stock);
  }
}

/** La casilla del costo de ahora, cuando ya llegó. */
const llego = (valor: string, etiqueta = 'Te costó') =>
  waitFor(() => {
    const casillas = screen.queryAllByLabelText(etiqueta).filter((e) => e.type === 'TextInput');
    expect(casillas.map((c) => c.props.value as unknown)).toEqual([valor]);
  });

describe('CA-20 · el producto nuevo', () => {
  it('pide «Precio de venta», «Te costó» y «¿Cuántos tienes ahora?», todo vacío', async () => {
    await abrirNuevo(servidor);
    for (const casilla of ['Precio de venta', 'Te costó', '¿Cuántos tienes ahora?']) {
      expect(await escrito(casilla)).toBe('');
    }
    // 017: el mínimo también lo dice.
    expect(screen.getAllByText('unidades')).toHaveLength(2);
    expect(screen.getByText(TXT.ayudaStock)).toBeOnTheScreen();
    expect(screen.queryByText(/Ganas|Pierdes|No ganas/)).toBeNull();
    expect(screen.queryByText('Buscando…')).toBeNull();
    // Uno que todavía no existe no tiene costo que pedir.
    expect(servidor.de('ver_producto_dueno')).toEqual([]);
  });

  it('por kilo cambian los rótulos, y el teclado deja escribir punto o coma', async () => {
    await abrirNuevo(servidor);
    await elegir('Por kilo');
    for (const casilla of [
      'Precio del kilo',
      'Te costó el kilo',
      '¿Cuántos kilos tienes ahora?',
    ]) {
      const { props } = await campo(casilla);
      expect(['decimal-pad', 'numeric', 'decimal']).toContain(props.keyboardType ?? props.inputMode);
    }
    expect(screen.getAllByText('kilos')).toHaveLength(2);
    expect(screen.queryByText('unidades')).toBeNull();
    expect(screen.queryByLabelText('Precio de venta')).toBeNull();
    expect(screen.queryByLabelText('Te costó')).toBeNull();
    expect(screen.queryByLabelText('¿Cuántos tienes ahora?')).toBeNull();
  });

  it.each([
    ['0.70', '0.55', 'Ganas S/ 0.15 por unidad.', false],
    ['0.70', '0,70', 'No ganas ni pierdes.', false],
    ['0.70', 'S/ 0.75', 'Pierdes S/ 0.05 por unidad.', true],
  ])('a %s, si costó %s: «%s»', async (precio, costo, frase, rojo) => {
    await abrirNuevo(servidor);
    await llenar({ precio, costo });
    expect(screen.getByText(frase)).toBeOnTheScreen();
    if (rojo) expect(colorDe(frase)).toBe(ROJO);
    else expect(colorDe(frase)).not.toBe(ROJO);
    expect(await tocable('Guardar producto')).toBeEnabled();
  });

  it('sigue a lo que se escribe, y sin costo o sin precio no dice nada', async () => {
    await abrirNuevo(servidor);
    await llenar({ precio: '0.70', costo: '0.55' });
    expect(screen.getByText('Ganas S/ 0.15 por unidad.')).toBeOnTheScreen();
    for (const [etiqueta, texto] of [
      ['Te costó', ''],
      ['Te costó', '0.555'],
      ['Te costó', '0'],
    ] as const) {
      await escribir(etiqueta, texto);
      expect(screen.queryByText(/Ganas|Pierdes|No ganas/)).toBeNull();
    }
    await escribir('Te costó', '0.55');
    await escribir('Precio de venta', '');
    expect(screen.queryByText(/Ganas|Pierdes|No ganas/)).toBeNull();
    await escribir('Precio de venta', '0.50');
    expect(screen.getByText('Pierdes S/ 0.05 por unidad.')).toBeOnTheScreen();
  });

  it('por kilo dice «por kilo»', async () => {
    await abrirNuevo(servidor);
    await llenar({ kilo: true, precio: '3.50', costo: '2.25' });
    expect(screen.getByText('Ganas S/ 1.25 por kilo.')).toBeOnTheScreen();
    await escribir('Te costó el kilo', '4');
    expect(screen.getByText('Pierdes S/ 0.50 por kilo.')).toBeOnTheScreen();
  });

  it.each([
    ['', {}],
    ['0', { stock: 0 }],
    [' 0060 ', { stock: 60 }],
    ['99999', { stock: 99_999 }],
  ])('crear con el stock «%s»: vacío no va, y 0 sí', async (stock, enviado) => {
    await abrirNuevo(servidor);
    await llenar({ costo: '0.55', stock });
    await guardar();
    expect(guardados()).toHaveLength(1);
    expect(cuerpo(0)).toStrictEqual({
      datos: { nombre: 'Huevo suelto', se_vende_por: 'unidad', precio: 70, ...enviado },
      costo: 55,
    });
  });

  it('sin «Te costó» no envía costo, y el detalle invita a escribirlo', async () => {
    await abrirNuevo(servidor);
    await llenar({ stock: '0' });
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: { nombre: 'Huevo suelto', se_vende_por: 'unidad', precio: 70, stock: 0 },
    });
    expect(await screen.findByText(TXT.faltaCosto)).toBeOnTheScreen();
    await seLeen('0', 'en stock');
  });

  it('con stock y costo, el detalle ya los muestra', async () => {
    const app = await abrirNuevo(servidor);
    await llenar({ costo: '0.55', stock: '60' });
    await guardar();
    await seLeen('60', 'en stock', 'S/ 0.55', 'te cuesta', 'S/ 0.15', 'ganas c/u');
    expect(app.getPathname()).toBe(`/producto/${idDeRuta(guardados()[0]!)}`);
  });

  it('por kilo: «2.5» son 2500 gramos, y debajo se lee en palabras', async () => {
    await abrirNuevo(servidor);
    await llenar({ kilo: true, precio: '3.50', costo: '2.25', stock: '2,500' });
    expect(screen.getByText('2 kilos y 500 gramos')).toBeOnTheScreen();
    await escribir('¿Cuántos kilos tienes ahora?', '0.150');
    expect(screen.getByText('150 gramos')).toBeOnTheScreen();
    await escribir('¿Cuántos kilos tienes ahora?', '2.5');
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: { nombre: 'Huevo suelto', se_vende_por: 'kilo', precio: 350, stock: 2500 },
      costo: 225,
    });
    await seLeen('2.5 kg', 'en stock', 'S/ 2.25', 'te cuesta el kilo');
  });

  it('los topes de arriba sí se envían', async () => {
    await abrirNuevo(servidor);
    await llenar({ kilo: true, precio: '99999.99', costo: '99999.99', stock: '9999.999' });
    await guardar();
    expect(cuerpo(0)).toMatchObject({ datos: { stock: 9_999_999 }, costo: 9_999_999 });
  });

  it.each([
    [false, '2.5', AVISO_DE_CANTIDAD.formaUnidad],
    [false, '-3', AVISO_DE_CANTIDAD.formaUnidad],
    [false, '100000', AVISO_DE_CANTIDAD.hayAltoUnidad],
    [true, 'medio', AVISO_DE_CANTIDAD.formaKilo],
    [true, '10000', AVISO_DE_CANTIDAD.hayAltoKilo],
  ])('CA-18 · stock (por kilo: %s) «%s»: avisa y no envía', async (kilo, stock, aviso) => {
    await abrirNuevo(servidor);
    await llenar({ kilo, stock });
    await guardar();
    expect(screen.getByText(aviso)).toBeOnTheScreen();
    expect(guardados()).toEqual([]);
    expect(await escrito(kilo ? '¿Cuántos kilos tienes ahora?' : '¿Cuántos tienes ahora?')).toBe(
      stock,
    );
  });

  it.each([
    ['0', 'Escribe cuánto pagaste, o déjalo vacío.'],
    ['100000', 'Lo más que puedes anotar es S/ 99999.99.'],
    ['0.555', 'Escribe el monto así: 10.50'],
    ['barato', 'Escribe el monto así: 10.50'],
  ])('«Te costó» en «%s»: avisa y no envía', async (costo, aviso) => {
    await abrirNuevo(servidor);
    await llenar({ costo });
    await guardar();
    expect(screen.getByText(aviso)).toBeOnTheScreen();
    expect(avisos()).toContain(aviso);
    expect(guardados()).toEqual([]);
    expect(await escrito('Te costó')).toBe(costo);
  });
});

describe('CA-20 · editar el costo', () => {
  /** 12 gaseosas por S/ 10.00: se ve «0.83» y se guarda 1000 y 12. */
  const EXACTO = { pagado: 1000, cantidad: 12 };

  async function editar(producto = PAN) {
    conCosto(servidor, producto, EXACTO.pagado, EXACTO.cantidad);
    await abrirEdicion(servidor, producto);
  }

  /** Del detalle a editar, con esa respuesta para lo que pida la edición y no para el detalle. */
  async function editarCon(respuesta: Respuesta | Promise<Respuesta>) {
    conCosto(servidor, PAN, EXACTO.pagado, EXACTO.cantidad);
    await abrirDetalle(servidor, PAN);
    await seLeen('S/ 0.83', 'te cuesta');
    servidor.responder('ver_producto_dueno', respuesta);
    await tocar('Editar producto');
    await campo('Código de barras');
  }

  it('trae el de ahora, dice la ganancia y no pide stock', async () => {
    await editar(GASEOSA);
    await llego('0.83');
    expect(screen.getByText('Ganas S/ 2.17 por unidad.')).toBeOnTheScreen();
    expect(screen.queryByLabelText('¿Cuántos tienes ahora?')).toBeNull();
    expect(screen.queryByText(TXT.ayudaStock)).toBeNull();
  });

  it('por kilo trae el del kilo', async () => {
    conCosto(servidor, PAPA, 4500, 20_000);
    await abrirEdicion(servidor, PAPA);
    await llego('2.25', 'Te costó el kilo');
    expect(await escrito('Precio del kilo')).toBe('3.50');
    expect(screen.queryByLabelText('¿Cuántos kilos tienes ahora?')).toBeNull();
  });

  it('CA-11 · cambiar solo el nombre no envía costo y deja el exacto', async () => {
    await editar(GASEOSA);
    await llego('0.83');
    await escribir('Nombre', 'Gaseosa de litro');
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: {
        codigo: GASEOSA.codigo,
        nombre: 'Gaseosa de litro',
        se_vende_por: 'unidad',
        precio: 300,
        edicion: 1,
      },
    });
    expect(servidor.costo(GASEOSA.id)).toEqual(EXACTO);
  });

  it('si otro celular cambió el costo y aquí no se tocó, no se pisa', async () => {
    await editar();
    await llego('0.83');
    servidor.ponerCosto(PAN.id, 99, 1);
    await guardar();
    expect(cuerpo(0)).not.toHaveProperty('costo');
    expect(servidor.costo(PAN.id)).toEqual({ pagado: 99, cantidad: 1 });
  });

  it('si se cambia, se envía con el que se veía, y el detalle muestra el nuevo', async () => {
    await editar();
    await llego('0.83');
    await escribir('Te costó', '0,25');
    expect(screen.getByText('Ganas S/ 0.05 por unidad.')).toBeOnTheScreen();
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: {
        codigo: PAN.codigo,
        nombre: PAN.nombre,
        se_vende_por: 'unidad',
        precio: 30,
        edicion: 1,
      },
      costo: 25,
      // El par tal como llegó del servidor, sin dividir.
      costo_visto: EXACTO,
    });
    expect(servidor.costo(PAN.id)).toEqual({ pagado: 25, cantidad: 1 });
    // Cambiar solo el costo no sube la `version`: el detalle igual tiene que enterarse.
    expect(servidor.producto(PAN.id).version).toBe(PAN.version);
    await seLeen('S/ 0.25', 'te cuesta', 'S/ 0.05', 'ganas c/u');
  });

  it('perdiendo lo dice en rojo y deja guardar', async () => {
    await editar();
    await llego('0.83');
    expect(screen.getByText('Pierdes S/ 0.53 por unidad.')).toBeOnTheScreen();
    expect(colorDe('Pierdes S/ 0.53 por unidad.')).toBe(ROJO);
    await escribir('Te costó', '0.90');
    await guardar();
    expect(cuerpo(0)).toMatchObject({ costo: 90 });
  });

  it('si se borra, pide escribirlo y no envía', async () => {
    await editar();
    await llego('0.83');
    await escribir('Te costó', '');
    await guardar();
    expect(screen.getByText(TXT.escribeCuantoCosto)).toBeOnTheScreen();
    expect(guardados()).toEqual([]);
  });

  it('mientras llega dice «Buscando…», y lo que llega no pisa lo que se escriba', async () => {
    let soltar: (respuesta: Respuesta) => void = () => {};
    await editarCon(new Promise<Respuesta>((resolver) => (soltar = resolver)));
    await avanzar(500);
    const buscando = [
      ...screen.queryAllByDisplayValue('Buscando…'),
      ...screen.queryAllByPlaceholderText('Buscando…'),
      ...screen.queryAllByText('Buscando…'),
    ];
    expect(buscando.length).toBeGreaterThan(0);
    const casilla = await campo('Te costó');
    const sePuedeEscribir = casilla.props.editable !== false && casilla.props.readOnly !== true;
    if (sePuedeEscribir) await escribir('Te costó', '0.40');
    soltar({ status: 200, cuerpo: { producto: PAN, costo: EXACTO } });
    await avanzar(500);
    await llego(sePuedeEscribir ? '0.40' : '0.83');
    expect(screen.queryByDisplayValue('Buscando…')).toBeNull();
    expect(screen.queryByPlaceholderText('Buscando…')).toBeNull();
    expect(screen.queryByText('Buscando…')).toBeNull();
    await guardar();
    if (sePuedeEscribir) expect(cuerpo(0)).toMatchObject({ costo: 40 });
    else expect(cuerpo(0)).not.toHaveProperty('costo');
  });

  it('sin costo y sin escribirlo, se guarda igual', async () => {
    await abrirEdicion(servidor, VELA);
    await llego('');
    expect(screen.queryByText(TXT.noPudimosVerCosto)).toBeNull();
    await escribir('Nombre', 'Vela grande');
    await guardar();
    expect(cuerpo(0)).not.toHaveProperty('costo');
    expect(servidor.producto(VELA.id).nombre).toBe('Vela grande');
    expect(screen.queryByText(TXT.escribeCuantoCosto)).toBeNull();
  });

  it.each<[string, Respuesta]>([
    ['no hay conexión', 'sin_conexion'],
    ['el servidor no puede', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('si %s al traerlo, lo dice y vacío queda igual', async (_, respuesta) => {
    await editarCon(respuesta);
    await avanzar(500);
    expect(screen.getByText(TXT.noPudimosVerCosto)).toBeOnTheScreen();
    expect(await escrito('Te costó')).toBe('');
    await guardar();
    expect(cuerpo(0)).not.toHaveProperty('costo');
    expect(servidor.costo(PAN.id)).toEqual(EXACTO);
  });

  it('si no se pudo traer y se escribe, se envía; lo dice y el segundo toque guarda', async () => {
    await editarCon('sin_conexion');
    await avanzar(500);
    await escribir('Te costó', '0.21');
    await guardar();
    expect(cuerpo(0)).toMatchObject({ costo: 21 });
    expect(cuerpo(0)).not.toHaveProperty('costo_visto');
    // Había un costo que no se vio: el servidor no lo pisa.
    expect(await screen.findByText(parte('Te cuesta S/ 0.83.'))).toBeOnTheScreen();
    expect(servidor.costo(PAN.id)).toEqual(EXACTO);
    expect(await escrito('Te costó')).toBe('0.21');
    await guardar();
    expect(cuerpo(1)).toMatchObject({ costo: 21, costo_visto: EXACTO });
    expect(servidor.costo(PAN.id)).toEqual({ pagado: 21, cantidad: 1 });
  });

  it('sin costo a la vista no va ninguno como visto, y el detalle muestra el nuevo', async () => {
    await abrirEdicion(servidor, VELA);
    await llego('');
    await escribir('Te costó', '0.40');
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: {
        codigo: VELA.codigo,
        nombre: VELA.nombre,
        se_vende_por: 'unidad',
        precio: 100,
        edicion: 1,
      },
      costo: 40,
    });
    await seLeen('S/ 0.40', 'te cuesta', 'S/ 0.60', 'ganas c/u');
  });
});

describe('CA-7 · otro celular anota una compra mientras se escribe el costo', () => {
  const GLORIA_400 = unProducto(31, {
    nombre: 'Leche Gloria 400 g',
    precio: 450,
    stock: 5,
    contado: true,
  });
  const ANTES = { pagado: 380, cantidad: 1 };
  const DESPUES = { pagado: 4200, cantidad: 10 };
  const vistas = () => servidor.de('ver_producto_dueno').length;

  async function escribiendo(costo: string) {
    conCosto(servidor, GLORIA_400, ANTES.pagado, ANTES.cantidad);
    await abrirEdicion(servidor, GLORIA_400);
    await llego('3.80');
    await escribir('Te costó', costo);
  }

  const comprar = (precio?: number) =>
    servidor.otroCelularRecibe(GLORIA_400.id, { cantidad: 10, pagado: 4200, precio });

  /** El aviso de «cambió», con el costo que se volvió a pedir. */
  async function avisa(precio: string, costo: string) {
    expect(await screen.findByText(MENSAJE.productoCambiado)).toBeOnTheScreen();
    const ahora = `Ahora está así: Leche Gloria 400 g, por unidad, ${precio}.`;
    expect(screen.getByText(parte(ahora))).toBeOnTheScreen();
    expect(await screen.findByText(parte(`Te cuesta ${costo}.`))).toBeOnTheScreen();
  }

  it.each([
    ['y sube el precio', 480, 'S/ 4.80', 2],
    ['sin tocar el precio', undefined, 'S/ 4.50', 1],
  ])('%s: sigue el de la compra, lo dice y el segundo toque guarda', async (_, precio, s, ed) => {
    await escribiendo('4.00');
    comprar(precio);
    const antes = vistas();
    await guardar();
    expect(cuerpo(0)).toMatchObject({ costo: 400, costo_visto: ANTES });
    await avisa(s, 'S/ 4.20');
    expect(vistas()).toBe(antes + 1);
    expect(servidor.costo(GLORIA_400.id)).toEqual(DESPUES);
    expect(await escrito('Te costó')).toBe('4.00');

    await guardar();
    expect(cuerpo(1)).toMatchObject({ costo: 400, costo_visto: DESPUES, datos: { edicion: ed } });
    expect(servidor.costo(GLORIA_400.id)).toEqual({ pagado: 400, cantidad: 1 });
    await seLeen('S/ 4.00', 'te cuesta');
  });

  it('si vuelve a comprar antes del segundo toque, vuelve a preguntar', async () => {
    await escribiendo('4.00');
    comprar();
    await guardar();
    await avisa('S/ 4.50', 'S/ 4.20');
    servidor.ponerCosto(GLORIA_400.id, 439, 1);
    await guardar();
    await avisa('S/ 4.50', 'S/ 4.39');
    expect(servidor.costo(GLORIA_400.id)).toEqual({ pagado: 439, cantidad: 1 });
  });

  it('cambiando solo el nombre, el aviso dice el costo y este no se envía', async () => {
    conCosto(servidor, GLORIA_400, ANTES.pagado, ANTES.cantidad);
    await abrirEdicion(servidor, GLORIA_400);
    await llego('3.80');
    comprar(480);
    await escribir('Nombre', 'Leche Gloria grande');
    await guardar();
    await avisa('S/ 4.80', 'S/ 4.20');
    await guardar();
    expect(cuerpo(1)).not.toHaveProperty('costo');
    expect(cuerpo(1)).not.toHaveProperty('costo_visto');
    expect(servidor.costo(GLORIA_400.id)).toEqual(DESPUES);
  });
});

describe('CA-12 · pasar de unidad a kilo, o al revés', () => {
  const NOTA =
    'Hay 24 unidades anotadas. Al guardar, queda sin contar. Después toca «Contar» y escribe cuántos kilos hay.';

  async function aKilo() {
    conCosto(servidor, GASEOSA, 4000, 20);
    const app = await abrirEdicion(servidor, GASEOSA);
    await llego('2.00');
    await elegir('Por kilo');
    return app;
  }

  it('avisa lo que se pierde, a la vista aunque la pantalla sea baja, y vacía «Te costó»', async () => {
    const bajar = jest.spyOn(ScrollView.prototype, 'scrollToEnd').mockImplementation(() => {});
    await aKilo();
    expect(bajar).toHaveBeenCalledTimes(1);
    expect(screen.getByText(NOTA)).toBeOnTheScreen();
    expect(await escrito('Te costó el kilo')).toBe('');
    expect(await escrito('Precio del kilo')).toBe('3.00');
    expect(screen.queryByText(/Ganas|Pierdes|No ganas/)).toBeNull();
  });

  it('guardar así lo deja sin contar y sin costo', async () => {
    await aKilo();
    await guardar();
    expect(cuerpo(0)).toStrictEqual({
      datos: {
        codigo: GASEOSA.codigo,
        nombre: GASEOSA.nombre,
        se_vende_por: 'kilo',
        precio: 300,
        edicion: 1,
      },
    });
    await seLeen('—', 'sin contar');
    expect(await screen.findByText(TXT.faltaCosto)).toBeOnTheScreen();
    await tocable('Contar');
  });

  it('con el costo del kilo escrito, se envía', async () => {
    await aKilo();
    await escribir('Te costó el kilo', '12');
    await guardar();
    expect(cuerpo(0)).toMatchObject({ datos: { se_vende_por: 'kilo' }, costo: 1200 });
    await seLeen('—', 'sin contar', 'S/ 12.00', 'te cuesta el kilo');
  });

  it('volver a unidad antes de guardar quita el aviso y no cambia el costo', async () => {
    await aKilo();
    await elegir('Por unidad');
    expect(screen.queryByText(/queda sin contar/)).toBeNull();
    await guardar();
    expect(screen.queryByText(TXT.escribeCuantoCosto)).toBeNull();
    expect(cuerpo(0)).not.toHaveProperty('costo');
    expect(servidor.costo(GASEOSA.id)).toEqual({ pagado: 4000, cantidad: 20 });
    expect(servidor.producto(GASEOSA.id)).toMatchObject({ stock: 24, contado: true });
  });

  it('de kilo a unidad también avisa y vacía', async () => {
    conCosto(servidor, PAPA, 225, 1000);
    await abrirEdicion(servidor, PAPA);
    await llego('2.25', 'Te costó el kilo');
    await elegir('Por unidad');
    expect(screen.getByText(/queda sin contar/)).toBeOnTheScreen();
    expect(await escrito('Te costó')).toBe('');
  });

  it('uno sin contar no avisa', async () => {
    await abrirEdicion(servidor, VELA);
    await elegir('Por kilo');
    expect(screen.queryByText(/queda sin contar|anotadas/)).toBeNull();
  });
});

describe('CA-10 · reintentar un producto que ya se había creado', () => {
  /** Se crea, el servidor guarda, la respuesta se pierde y se cambia algo antes de repetir. */
  async function creadoSinRespuesta(llenado: Nuevo) {
    const app = await abrirNuevo(servidor);
    await llenar({ precio: '4.50', ...llenado });
    perderRespuesta('/v1/dueno/productos/');
    await guardar();
    expect(guardados()).toHaveLength(1);
    return app;
  }

  it('repetir igual no crea otro ni suma el stock', async () => {
    await creadoSinRespuesta({ costo: '0.55', stock: '60' });
    await guardar();
    expect(idDeRuta(guardados()[1]!)).toBe(idDeRuta(guardados()[0]!));
    expect(cuerpo(1)).toStrictEqual(cuerpo(0));
    await seLeen('60', 'en stock', 'S/ 0.55', 'te cuesta');
    expect(servidor.movimientos()).toHaveLength(1);
  });

  it('si desde entonces hubo una compra, dice el costo de ahora y el segundo toque guarda', async () => {
    await creadoSinRespuesta({ costo: '0.55', stock: '60' });
    const id = idDeRuta(guardados()[0]!);
    servidor.otroCelularRecibe(id, { cantidad: 10, pagado: 700 });
    await guardar();
    expect(await screen.findByText(MENSAJE.productoCambiado)).toBeOnTheScreen();
    const ahora = 'Ahora está así: Huevo suelto, por unidad, S/ 4.50, hay 70.';
    expect(screen.getByText(parte(ahora))).toBeOnTheScreen();
    expect(await screen.findByText(parte('Te cuesta S/ 0.70.'))).toBeOnTheScreen();
    expect(servidor.costo(id)).toEqual({ pagado: 700, cantidad: 10 });
    await guardar();
    expect(cuerpo(2)).toMatchObject({ costo: 55, costo_visto: { pagado: 700, cantidad: 10 } });
    expect(servidor.costo(id)).toEqual({ pagado: 55, cantidad: 1 });
  });

  it.each<[string, Nuevo, (n: Nuevo) => Promise<void>, string]>([
    [
      'con stock, cambiando el precio',
      { stock: '60' },
      () => escribir('Precio de venta', '4.80'),
      'Ahora está así: Huevo suelto, por unidad, S/ 4.50, hay 60.',
    ],
    [
      'cambiando el stock',
      { stock: '60' },
      () => escribir('¿Cuántos tienes ahora?', '50'),
      'Ahora está así: Huevo suelto, por unidad, S/ 4.50, hay 60.',
    ],
    [
      'sin stock',
      {},
      () => escribir('Precio de venta', '4.80'),
      'Ahora está así: Huevo suelto, por unidad, S/ 4.50, sin contar.',
    ],
    [
      'por kilo',
      { kilo: true, stock: '2.5' },
      () => escribir('Precio del kilo', '4.80'),
      'Ahora está así: Huevo suelto, por kilo, S/ 4.50, hay 2.5 kg.',
    ],
  ])(
    '%s: dice cuánto hay y la casilla del stock deja su lugar',
    async (_, llenado, cambiar, ahora) => {
      await creadoSinRespuesta(llenado);
      await cambiar(llenado);
      await guardar();
      expect(await screen.findByText(MENSAJE.productoCambiado)).toBeOnTheScreen();
      expect(screen.getByText(ahora)).toBeOnTheScreen();
      expect(screen.getByText(TXT.paraCambiarStock)).toBeOnTheScreen();
      expect(screen.queryByLabelText(/¿Cuántos (kilos )?tienes ahora\?/)).toBeNull();

      await guardar();
      const enviado = cuerpo(2) as { datos: Record<string, unknown> };
      expect(enviado.datos).not.toHaveProperty('stock');
      expect(enviado.datos.edicion).toBe(1);
      expect(idDeRuta(guardados()[2]!)).toBe(idDeRuta(guardados()[0]!));
      await tocable('Editar producto');
    },
  );

  it('antes del choque, la casilla del stock sigue', async () => {
    await creadoSinRespuesta({ stock: '60' });
    expect(await escrito('¿Cuántos tienes ahora?')).toBe('60');
    expect(screen.queryByText(TXT.paraCambiarStock)).toBeNull();
  });
});
