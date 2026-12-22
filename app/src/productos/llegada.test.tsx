// 12c «Llegó mercadería» (spec 005): CA-20, CA-18, CA-2, CA-3 y CA-4 en la pantalla. Textos:
// plan.md, «Pantallas»; lo que viaja y los avisos: valores.md. Lo común con «Corregir» (sin
// internet, sin respuesta, doble toque) está en `hojas.test.tsx`.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  avisos,
  campo,
  error,
  escribir,
  escrito,
  guardarSesion,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  UUID,
  uuid,
} from '../acceso/tests/apoyo';
import { AVISO_DE_CANTIDAD } from '../tests/valores-stock';
import { unProducto } from './tests/datos';
import { abrirDetalle, abrirEn, tarjeta } from './tests/pantallas';
import {
  abrirLlegada,
  botonDeHoja,
  colorDe,
  conCosto,
  cuerpoDe,
  encima,
  enviar,
  idDeRuta,
  PAN,
  PAPA,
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
  // La app anota con la ruta del dueño.
  expect(servidor.de('recibir_mercaderia')).toEqual([]);
  jest.restoreAllMocks();
});

const enviados = () => servidor.de('recibir_mercaderia_dueno');
const cuerpo = (n: number) => cuerpoDe(enviados()[n]!);

const CUANTO = '¿Cuánto llegó?';
const PAGO = '¿Cuánto pagaste por todo? (opcional)';
const QUIEN = '¿A quién le compraste? (opcional)';
const PRECIO = 'Precio de venta';

/** La pantalla de encima es el detalle, con ese aviso verde. */
async function volvio(app: { getPathname(): string }, id: string, aviso: string) {
  expect(await screen.findByText(aviso)).toBeOnTheScreen();
  await tocable('Editar producto');
  expect(app.getPathname()).toBe(`/producto/${id}`);
  expect(avisos()).toContain(aviso);
  expect(colorDe(aviso)).not.toBe(ROJO);
  expect(screen.queryByText('Llegó mercadería')).toBeNull();
}

describe('CA-20 · la hoja', () => {
  it('abre sobre el detalle con sus textos, el precio de ahora y nada más escrito', async () => {
    const app = await abrirLlegada(servidor);
    expect(app.getPathname()).toBe(`/llegada/${PAN.id}`);
    for (const texto of ['Llegó mercadería', 'Pan francés · hay 46', CUANTO, PAGO, QUIEN, PRECIO]) {
      expect(encima().getByText(texto)).toBeOnTheScreen();
    }
    expect(encima().getByText('unidades')).toBeOnTheScreen();
    for (const casilla of [CUANTO, PAGO, QUIEN]) expect(await escrito(casilla)).toBe('');
    expect(await escrito(PRECIO)).toBe('0.30');
    expect(encima().queryByText(/Nadie lo ha contado/)).toBeNull();
    await tocable('Sumar al stock');
  });

  it('«Cerrar» vuelve al detalle sin enviar nada ni avisar', async () => {
    const app = await abrirLlegada(servidor);
    await escribir(CUANTO, '50');
    await tocar('Cerrar');
    await tocable('Llegó más');
    expect(app.getPathname()).toBe(`/producto/${PAN.id}`);
    expect(screen.queryByText(/^Listo\./)).toBeNull();
    expect(enviados()).toEqual([]);
  });

  it('el botón dice cuánto va a sumar', async () => {
    await abrirLlegada(servidor);
    await escribir(CUANTO, ' 0050 ');
    await tocable('Sumar 50 al stock');
    await escribir(CUANTO, '');
    await tocable('Sumar al stock');
  });

  it('por kilo pide kilos, los lee en palabras y deja escribir punto o coma', async () => {
    await abrirLlegada(servidor, PAPA);
    expect(encima().getByText('Papa amarilla · hay 2.5 kg')).toBeOnTheScreen();
    expect(encima().getByText('kilos')).toBeOnTheScreen();
    expect(encima().queryByText('unidades')).toBeNull();
    const { props } = await campo(CUANTO);
    expect(['decimal-pad', 'numeric', 'decimal']).toContain(props.keyboardType ?? props.inputMode);
    await escribir(CUANTO, '2,500');
    expect(encima().getByText('2 kilos y 500 gramos')).toBeOnTheScreen();
    await tocable('Sumar 2.5 kg al stock');
    await escribir(CUANTO, '0.001');
    expect(encima().getByText('1 gramo')).toBeOnTheScreen();
  });

  it('uno sin contar lo dice, y avisa lo que ya hubiera', async () => {
    await abrirLlegada(servidor, VELA);
    expect(encima().getByText('Vela misionera · sin contar')).toBeOnTheScreen();
    expect(encima().getByText(TXT.nadieLoConto)).toBeOnTheScreen();
    expect(encima().queryByText(/· hay/)).toBeNull();
  });

  it('un enlace abre la hoja de un producto guardado, y «Cerrar» sale de ella', async () => {
    guardarSesion();
    servidor.productos = [PAN];
    const app = await abrirEn(`/llegada/${PAN.id}`);
    expect(await screen.findByText('Pan francés · hay 46')).toBeOnTheScreen();
    await tocar('Cerrar');
    await avanzar(500);
    expect(app.getPathname()).not.toMatch(/^\/llegada/);
  });

  it('de un producto que no está en el celular dice lo mismo que el detalle', async () => {
    guardarSesion();
    servidor.productos = [PAN];
    const app = await abrirEn(`/llegada/${uuid(123456)}`);
    expect(await screen.findByText(TXT.noEncontrado)).toBeOnTheScreen();
    expect(screen.queryByRole('button', { name: /al stock/ })).toBeNull();
    await tocar('Ver mis productos');
    await screen.findByText(PAN.nombre);
    expect(app.getPathname()).toBe('/productos');
    expect(enviados()).toEqual([]);
  });
});

/** Producto, lo que se escribe (cuánto llegó y cuánto se pagó) y la nota. */
const NOTAS: ['unidad' | 'kilo', number, string, string, string, boolean][] = [
  ['unidad', 30, '50', '10.00', 'Cada uno te costó S/ 0.20 y ganas S/ 0.10.', false],
  ['unidad', 350, '3', '10', 'Cada uno te costó S/ 3.33 y ganas S/ 0.17.', false],
  ['unidad', 100, '12', '10.00', 'Cada uno te costó S/ 0.83 y ganas S/ 0.17.', false],
  ['kilo', 350, '20', '45.00', 'Cada kilo te costó S/ 2.25 y ganas S/ 1.25.', false],
  [
    'unidad',
    30,
    '50',
    '17,50',
    'Cada uno te costó S/ 0.35 y lo vendes a S/ 0.30: pierdes S/ 0.05.',
    true,
  ],
  ['unidad', 30, '50', '15.00', 'Cada uno te costó S/ 0.30. No ganas ni pierdes.', false],
  ['unidad', 10, '100', '0.30', 'Cada uno te costó menos de S/ 0.01 y ganas S/ 0.10.', false],
];

describe('CA-2 · la nota de lo que costó', () => {
  it.each(NOTAS)(
    'por %s a %i, llegan %s por S/ %s: «%s»',
    async (forma, precio, llega, pago, nota, rojo) => {
      await abrirLlegada(servidor, unProducto(30, { se_vende_por: forma, precio, contado: true }));
      await escribir(CUANTO, llega);
      await escribir(PAGO, pago);
      expect(encima().getByText(nota)).toBeOnTheScreen();
      if (rojo) expect(colorDe(nota)).toBe(ROJO);
      else expect(colorDe(nota)).not.toBe(ROJO);
      expect(encima().queryByText(/Escribe cuánto pagaste|queda lo que te costaba/)).toBeNull();
    },
  );

  it('sigue al precio que se escribe', async () => {
    await abrirLlegada(servidor);
    await escribir(CUANTO, '50');
    await escribir(PAGO, '10');
    await escribir(PRECIO, '0.15');
    expect(
      encima().getByText(
        'Cada uno te costó S/ 0.20 y lo vendes a S/ 0.15: pierdes S/ 0.05.',
      ),
    ).toBeOnTheScreen();
  });

  it.each([
    [PAN, 1000, 50, 'S/ 0.20 cada uno.'],
    [PAPA, 4500, 20_000, 'S/ 2.25 cada kilo.'],
  ])('sin lo pagado, queda lo que costaba (%#)', async (producto, pagado, cantidad, fin) => {
    conCosto(servidor, producto, pagado, cantidad);
    await abrirLlegada(servidor, producto);
    const nota = `Si no escribes cuánto pagaste, queda lo que te costaba: ${fin}`;
    expect(encima().getByText(nota)).toBeOnTheScreen();
  });

  it('sin lo pagado y sin saber el costo, pide escribirlo', async () => {
    await abrirLlegada(servidor, VELA);
    expect(
      encima().getByText('Escribe cuánto pagaste para saber cuánto ganas.'),
    ).toBeOnTheScreen();
    expect(encima().queryByText(/queda lo que te costaba/)).toBeNull();
  });
});

describe('CA-4 · sumar', () => {
  it('envía lo escrito una vez, y el detalle lo dice con el stock y el costo nuevos', async () => {
    const app = await abrirLlegada(servidor);
    await escribir(CUANTO, '50');
    await escribir(PAGO, '10.00');
    await escribir(QUIEN, 'Panadería San Juan');
    await enviar();
    expect(enviados()).toHaveLength(1);
    expect(enviados()[0]!.metodo).toBe('PUT');
    expect(idDeRuta(enviados()[0]!)).toMatch(UUID);
    expect(enviados()[0]!.ruta).toBe(`/v1/dueno/llegadas/${idDeRuta(enviados()[0]!)}`);
    expect(cuerpo(0)).toStrictEqual({
      llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad: 50 },
      pagado: 1000,
      proveedor: 'Panadería San Juan',
    });
    await volvio(app, PAN.id, 'Listo. Ahora hay 96.');
    await seLeen('96', 'en stock', 'S/ 0.20', 'te cuesta', 'S/ 0.10', 'ganas c/u');
    expect(servidor.compras()).toHaveLength(1);
    // La hoja no queda atrás: «Volver» va a la lista, que ya lo sabe, y el aviso es de una vez.
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
    expect(screen.getByText('Quedan 96')).toBeOnTheScreen();
    await fireEvent.press(await tarjeta(PAN.nombre));
    await tocable('Editar producto');
    expect(screen.queryByText(/^Listo\./)).toBeNull();
  });

  it('sin lo pagado ni proveedor, no van; el costo queda como estaba', async () => {
    conCosto(servidor, PAN, 1000, 50);
    const app = await abrirLlegada(servidor);
    await escribir(CUANTO, '4');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad: 4 },
    });
    await volvio(app, PAN.id, 'Listo. Ahora hay 50.');
    expect(servidor.costo(PAN.id)).toEqual({ pagado: 1000, cantidad: 50 });
  });

  it('el precio va solo si se cambió', async () => {
    const app = await abrirLlegada(servidor);
    await escribir(CUANTO, '1');
    await escribir(PRECIO, '0,40');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      llegada: { producto_id: PAN.id, se_vende_por: 'unidad', cantidad: 1, precio: 40 },
    });
    await volvio(app, PAN.id, 'Listo. Ahora hay 47.');
    expect(screen.getByText('S/ 0.40')).toBeOnTheScreen();
  });

  it('CA-3 · con costo 3.80 llegan 10 por S/ 42.00 y pasa a 4.20; sin lo pagado, sigue', async () => {
    const leche = unProducto(30, { precio: 500, stock: 2, contado: true });
    conCosto(servidor, leche, 380, 1);
    const app = await abrirDetalle(servidor, leche);
    await seLeen('S/ 3.80', 'te cuesta');
    for (const [pago, hay] of [
      ['42.00', 'Listo. Ahora hay 12.'],
      ['', 'Listo. Ahora hay 22.'],
    ] as const) {
      await tocar('Llegó más');
      await escribir(CUANTO, '10');
      await escribir(PAGO, pago);
      await enviar();
      await volvio(app, leche.id, hay);
      await seLeen('S/ 4.20', 'te cuesta', 'S/ 0.80', 'ganas c/u');
    }
    expect(idDeRuta(enviados()[1]!)).not.toBe(idDeRuta(enviados()[0]!));
  });

  it('por kilo viajan los gramos, y el aviso los dice en kilos', async () => {
    const app = await abrirLlegada(servidor, PAPA);
    await escribir(CUANTO, '2.5');
    await escribir(PAGO, '5');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      llegada: { producto_id: PAPA.id, se_vende_por: 'kilo', cantidad: 2500 },
      pagado: 500,
    });
    await volvio(app, PAPA.id, 'Listo. Ahora hay 5 kg.');
    await seLeen('5 kg', 'en stock', 'S/ 2.00', 'te cuesta el kilo');
  });

  it('si otro celular anotó mientras tanto, dice lo que hay de verdad', async () => {
    const app = await abrirLlegada(servidor);
    await escribir(CUANTO, '10');
    servidor.otroCelularRecibe(PAN.id, { cantidad: 5 });
    await enviar();
    await volvio(app, PAN.id, 'Listo. Ahora hay 61.');
  });

  it.each([
    [-5, '3', 'Listo. Todavía faltan registrar 2.'],
    [-2, '1', 'Listo. Todavía falta registrar 1.'],
    [-2, '2', 'Listo. Ahora hay 0.'],
  ])('con stock %i llegan %s: «%s»', async (stock, llega, aviso) => {
    const producto = unProducto(30, { stock, contado: true });
    const app = await abrirLlegada(servidor, producto);
    await escribir(CUANTO, llega);
    await enviar();
    await volvio(app, producto.id, aviso);
  });

  it('CA-21 · si llega otra entrega igual a una que quedó sin respuesta, no cree que sumó dos', async () => {
    const YA = 'Ya estaba guardado de antes. ';
    const OTRA = ' Si llegó más, toca «Llegó más» otra vez.';
    const app = await abrirLlegada(servidor);
    const llega = async () => {
      await escribir(CUANTO, '50');
      await escribir(PAGO, '10.00');
    };
    await llega();
    perderRespuesta('/v1/dueno/llegadas/');
    await enviar();
    await tocar('Cerrar');
    await tocable('Editar producto');
    // Más tarde llegan otros 50 por lo mismo: la hoja sigue llena con lo de antes.
    await avanzar(31_000);
    await tocar('Llegó más');
    await enviar();
    await volvio(app, PAN.id, `${YA}Ahora hay 96.${OTRA}`);
    expect(servidor.movimientos(PAN.id)).toHaveLength(1);
    // Hace lo que dice el aviso: la hoja está vacía, y ahora sí suma.
    await tocar('Llegó más');
    expect(await escrito(CUANTO)).toBe('');
    await llega();
    await enviar();
    await volvio(app, PAN.id, 'Listo. Ahora hay 146.');
    expect(servidor.movimientos(PAN.id)).toHaveLength(2);
  });
});

describe('CA-18 · lo mal escrito se avisa y no se envía', () => {
  it.each([
    [PAN, '', AVISO_DE_CANTIDAD.llegaNada],
    [PAN, '0', AVISO_DE_CANTIDAD.llegaNada],
    [PAN, '10000', AVISO_DE_CANTIDAD.llegaAltoUnidad],
    [PAN, '9'.repeat(400), AVISO_DE_CANTIDAD.llegaAltoUnidad],
    [PAN, '2.5', AVISO_DE_CANTIDAD.formaUnidad],
    [PAN, '１２', AVISO_DE_CANTIDAD.formaUnidad],
    [PAPA, '0.000', AVISO_DE_CANTIDAD.llegaNada],
    [PAPA, '1000', AVISO_DE_CANTIDAD.llegaAltoKilo],
    [PAPA, '1/2', AVISO_DE_CANTIDAD.formaKilo],
  ])('la cantidad (%#)', async (producto, cantidad, aviso) => {
    await abrirLlegada(servidor, producto);
    await escribir(CUANTO, cantidad);
    await enviar();
    expect(encima().getByText(aviso)).toBeOnTheScreen();
    expect(await escrito(CUANTO)).toBe(cantidad);
    expect(enviados()).toEqual([]);
  });

  it('los topes de arriba sí se envían', async () => {
    await abrirLlegada(servidor, PAPA);
    await escribir(CUANTO, '999.999');
    await enviar();
    expect(cuerpo(0)).toMatchObject({ llegada: { cantidad: 999_999 } });
  });

  it.each([
    ['0', 'Escribe cuánto pagaste, o déjalo vacío.'],
    ['100000', 'Lo más que puedes anotar es S/ 99999.99.'],
    ['diez', 'Escribe el monto así: 10.50'],
    ['10.505', 'Escribe el monto así: 10.50'],
  ])('lo pagado «%s»', async (pago, aviso) => {
    await abrirLlegada(servidor);
    await escribir(CUANTO, '50');
    await escribir(PAGO, pago);
    await enviar();
    expect(encima().getByText(aviso)).toBeOnTheScreen();
    expect(await escrito(PAGO)).toBe(pago);
    expect(enviados()).toEqual([]);
  });

  it.each(['0', '0.305'])('el precio «%s» no se envía', async (precio) => {
    await abrirLlegada(servidor);
    await escribir(CUANTO, '50');
    await escribir(PRECIO, precio);
    await enviar();
    expect(avisos().join(' ')).toMatch(/precio/i);
    expect(enviados()).toEqual([]);
  });

  it('un proveedor que el servidor no acepta: su mensaje, y lo escrito sigue', async () => {
    await abrirLlegada(servidor);
    servidor.responder(
      'recibir_mercaderia_dueno',
      error(422, 'proveedor_invalido', MENSAJE.proveedorInvalido),
    );
    await escribir(CUANTO, '50');
    await escribir(QUIEN, '...');
    await enviar();
    expect(encima().getByText(MENSAJE.proveedorInvalido)).toBeOnTheScreen();
    expect(await escrito(CUANTO)).toBe('50');
    expect(await escrito(QUIEN)).toBe('...');
    expect(await botonDeHoja()).toBeEnabled();
  });
});
