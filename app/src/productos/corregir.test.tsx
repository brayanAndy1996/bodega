// 23 «Corregir el stock» y «Contar» (spec 005): CA-20, CA-22, CA-8 y CA-9 en la pantalla.
// Textos: plan.md, «Pantallas»; lo que viaja y los motivos: valores.md. Lo común con «Llegó
// mercadería» (sin internet, sin respuesta, doble toque) está en `hojas.test.tsx`.
import { screen } from 'expo-router/testing-library';
import { Keyboard } from 'react-native';

import {
  avanzar,
  escribir,
  escrito,
  guardarSesion,
  prepararCelular,
  tocable,
  tocar,
  UUID,
  uuid,
} from '../acceso/tests/apoyo';
import { AVISO_DE_CANTIDAD } from '../tests/valores-stock';
import { unProducto } from './tests/datos';
import { abrirEn, elegida, elegir } from './tests/pantallas';
import {
  abrirCorregir,
  botonDeHoja,
  colorDe,
  cuantoEscrito,
  cuerpoDe,
  encima,
  enviar,
  escribirCuanto,
  GASEOSA,
  idDeRuta,
  MOTIVOS,
  PAN,
  PAPA,
  parte,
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
  jest.restoreAllMocks();
});

const enviados = () => servidor.de('corregir_stock');
const cuerpo = (n: number) => cuerpoDe(enviados()[n]!);
const MALOGRADO = 'Se malogró o se venció';

async function volvio(app: { getPathname(): string }, id: string, aviso: string) {
  expect(await screen.findByText(aviso)).toBeOnTheScreen();
  await tocable('Editar producto');
  expect(app.getPathname()).toBe(`/producto/${id}`);
  expect(colorDe(aviso)).not.toBe(ROJO);
}

const sinMotivos = () => {
  expect(encima().queryByText('¿Por qué?')).toBeNull();
  for (const [, texto] of MOTIVOS) expect(encima().queryByText(texto)).toBeNull();
};

describe('CA-20 · «Corregir el stock»', () => {
  it('abre con lo que dice la app, los cinco motivos sin marcar y la casilla vacía', async () => {
    const app = await abrirCorregir(servidor);
    expect(app.getPathname()).toBe(`/corregir/${PAN.id}`);
    for (const texto of [
      'Corregir el stock',
      'Pan francés · la app dice 46',
      '¿Cuánto hay de verdad?',
      '¿Por qué?',
      'unidades',
    ]) {
      expect(encima().getByText(texto)).toBeOnTheScreen();
    }
    expect(await cuantoEscrito()).toBe('');
    for (const [, texto] of MOTIVOS) expect(await elegida(texto)).toBe(false);
    expect(encima().queryByText(/de lo que dice la app|Es lo mismo/)).toBeNull();
    await tocable('Guardar');
  });

  it('«Cerrar» vuelve al detalle sin enviar nada', async () => {
    const app = await abrirCorregir(servidor);
    await escribirCuanto('40');
    await tocar('Cerrar');
    await tocable('Corregir');
    expect(app.getPathname()).toBe(`/producto/${PAN.id}`);
    expect(enviados()).toEqual([]);
  });

  it.each([
    [PAN, '40', 'Son 6 menos de lo que dice la app.', 'Guardar: hay 40'],
    [PAN, '50', 'Son 4 más de lo que dice la app.', 'Guardar: hay 50'],
    [PAN, '45', 'Es 1 menos de lo que dice la app.', 'Guardar: hay 45'],
    [PAN, '47', 'Es 1 más de lo que dice la app.', 'Guardar: hay 47'],
    [PAN, '0', 'Son 46 menos de lo que dice la app.', 'Guardar: hay 0'],
    [PAPA, '3', 'Son 0.5 kg más de lo que dice la app.', 'Guardar: hay 3 kg'],
    [PAPA, '2', 'Son 0.5 kg menos de lo que dice la app.', 'Guardar: hay 2 kg'],
  ])('dice la diferencia (%#)', async (producto, hay, diferencia, boton) => {
    await abrirCorregir(servidor, producto);
    await escribirCuanto(hay);
    expect(encima().getByText(diferencia)).toBeOnTheScreen();
    expect(await tocable(boton)).toBeEnabled();
  });

  it.each([
    [PAN, '46'],
    [PAPA, '2,500'],
  ])('con lo mismo no hay nada que corregir y el botón está apagado (%#)', async (p, hay) => {
    await abrirCorregir(servidor, p);
    await escribirCuanto(hay);
    expect(encima().getByText(TXT.loMismo)).toBeOnTheScreen();
    await elegir(MALOGRADO);
    expect(await botonDeHoja()).toBeDisabled();
    await enviar();
    expect(enviados()).toEqual([]);
  });

  it('sin elegir el motivo lo pide, cierra el teclado que lo taparía y no envía', async () => {
    await abrirCorregir(servidor);
    await escribirCuanto('40');
    const cerrarTeclado = jest.spyOn(Keyboard, 'dismiss');
    await enviar();
    expect(cerrarTeclado).toHaveBeenCalledTimes(1);
    expect(encima().getByText(TXT.eligeMotivo)).toBeOnTheScreen();
    expect(enviados()).toEqual([]);
    expect(await cuantoEscrito()).toBe('40');
  });

  it.each(MOTIVOS)('envía `%s` al elegir «%s», y el detalle lo dice', async (motivo, texto) => {
    const app = await abrirCorregir(servidor);
    await escribirCuanto('40');
    await elegir(texto);
    expect(await elegida(texto)).toBe(true);
    await enviar();
    expect(enviados()).toHaveLength(1);
    expect(enviados()[0]!.metodo).toBe('PUT');
    expect(idDeRuta(enviados()[0]!)).toMatch(UUID);
    expect(enviados()[0]!.ruta).toBe(`/v1/correcciones/${idDeRuta(enviados()[0]!)}`);
    expect(cuerpo(0)).toStrictEqual({
      producto_id: PAN.id,
      se_vende_por: 'unidad',
      habia: 46,
      hay: 40,
      motivo,
    });
    await volvio(app, PAN.id, 'Listo. Ahora hay 40.');
    await seLeen('40', 'en stock');
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(screen.getByText('Quedan 40')).toBeOnTheScreen();
  });

  it('solo un motivo queda marcado', async () => {
    await abrirCorregir(servidor);
    await elegir('Conté y no coincidía');
    await elegir(MALOGRADO);
    expect(await elegida('Conté y no coincidía')).toBe(false);
    expect(await elegida(MALOGRADO)).toBe(true);
  });

  it('por kilo viajan los gramos, y el aviso los dice en kilos', async () => {
    const app = await abrirCorregir(servidor, PAPA);
    expect(encima().getByText('Papa amarilla · la app dice 2.5 kg')).toBeOnTheScreen();
    await escribirCuanto('3,000');
    expect(encima().getByText('3 kilos')).toBeOnTheScreen();
    await elegir('Me equivoqué al anotar');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      producto_id: PAPA.id,
      se_vende_por: 'kilo',
      habia: 2500,
      hay: 3000,
      motivo: 'mal_anotado',
    });
    await volvio(app, PAPA.id, 'Listo. Ahora hay 3 kg.');
  });

  it.each([
    [PAN, '', AVISO_DE_CANTIDAD.hayVacio],
    [PAN, '100000', AVISO_DE_CANTIDAD.hayAltoUnidad],
    [PAN, '2.5', AVISO_DE_CANTIDAD.formaUnidad],
    [PAPA, '10000', AVISO_DE_CANTIDAD.hayAltoKilo],
    [PAPA, 'medio', AVISO_DE_CANTIDAD.formaKilo],
  ])('CA-18 · lo mal escrito se avisa y no se envía (%#)', async (producto, hay, aviso) => {
    await abrirCorregir(servidor, producto);
    await escribirCuanto(hay);
    await elegir(MALOGRADO);
    await enviar();
    expect(encima().getByText(aviso)).toBeOnTheScreen();
    expect(await cuantoEscrito()).toBe(hay);
    expect(enviados()).toEqual([]);
  });
});

describe('CA-22 · el stock cambia mientras se cuenta', () => {
  it('la hoja no cambia la cuenta en silencio: pregunta, y el segundo toque guarda', async () => {
    const app = await abrirCorregir(servidor);
    await escribirCuanto('40');
    await elegir(MALOGRADO);
    servidor.otroCelularMueve(PAN.id, { stock: 44 });
    // Baja a la lista guardada, pero la hoja sigue comparando con lo que mostró.
    await avanzar(31_000);
    expect(encima().getByText('Pan francés · la app dice 46')).toBeOnTheScreen();
    expect(encima().getByText('Son 6 menos de lo que dice la app.')).toBeOnTheScreen();

    await enviar();
    expect(cuerpo(0)).toMatchObject({ habia: 46, hay: 40 });
    expect(encima().getByText(parte('El stock cambió mientras contabas.'))).toBeOnTheScreen();
    expect(encima().getByText(parte('La app decía 46 y ahora dice 44.'))).toBeOnTheScreen();
    expect(encima().getByText('Pan francés · la app dice 44')).toBeOnTheScreen();
    expect(encima().getByText('Son 4 menos de lo que dice la app.')).toBeOnTheScreen();
    expect(await cuantoEscrito()).toBe('40');
    expect(await elegida(MALOGRADO)).toBe(true);
    expect(servidor.producto(PAN.id).stock).toBe(44);

    await enviar();
    expect(cuerpo(1)).toMatchObject({ habia: 44, hay: 40, motivo: 'se_malogro' });
    await volvio(app, PAN.id, 'Listo. Ahora hay 40.');
  });

  it('si vuelve a cambiar, vuelve a preguntar', async () => {
    await abrirCorregir(servidor);
    await escribirCuanto('40');
    await elegir(MALOGRADO);
    servidor.otroCelularMueve(PAN.id, { stock: 44 });
    await enviar();
    servidor.otroCelularMueve(PAN.id, { stock: 42 });
    await enviar();
    expect(encima().getByText(parte('La app decía 44 y ahora dice 42.'))).toBeOnTheScreen();
    expect(servidor.producto(PAN.id).stock).toBe(42);
  });

  it('por kilo lo dice en kilos', async () => {
    await abrirCorregir(servidor, PAPA);
    await escribirCuanto('1');
    await elegir(MALOGRADO);
    servidor.otroCelularMueve(PAPA.id, { stock: 2000 });
    await enviar();
    expect(encima().getByText(parte('La app decía 2.5 kg y ahora dice 2 kg.'))).toBeOnTheScreen();
  });
});

describe('CA-20 · «Contar», sin haberlo contado nadie', () => {
  it('no compara con nada ni pregunta por qué', async () => {
    const app = await abrirCorregir(servidor, VELA);
    expect(app.getPathname()).toBe(`/corregir/${VELA.id}`);
    for (const texto of ['Contar', 'Vela misionera · sin contar', '¿Cuánto hay?', 'unidades']) {
      expect(encima().getByText(texto)).toBeOnTheScreen();
    }
    expect(encima().queryByText('Corregir el stock')).toBeNull();
    sinMotivos();
    await escribirCuanto('40');
    expect(encima().queryByText(/de lo que dice la app|Es lo mismo/)).toBeNull();
    await tocable('Guardar: hay 40');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      producto_id: VELA.id,
      se_vende_por: 'unidad',
      habia: 0,
      hay: 40,
    });
    await volvio(app, VELA.id, 'Listo. Ahora hay 40.');
    await seLeen('40', 'en stock');
    await tocable('Corregir');
  });

  it('0 también vale, aunque la app ya diga 0', async () => {
    const app = await abrirCorregir(servidor, VELA);
    await escribirCuanto('0');
    expect(await tocable('Guardar: hay 0')).toBeEnabled();
    expect(encima().queryByText(TXT.loMismo)).toBeNull();
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      producto_id: VELA.id,
      se_vende_por: 'unidad',
      habia: 0,
      hay: 0,
    });
    await volvio(app, VELA.id, 'Listo. Ahora hay 0.');
  });

  it('006 · con stock negativo sigue diciendo «sin contar», y envía el que había', async () => {
    const producto = { ...GASEOSA, stock: -2, contado: false };
    const app = await abrirCorregir(servidor, producto);
    expect(encima().getByText('Gaseosa 500 ml · sin contar')).toBeOnTheScreen();
    await escribirCuanto('5');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      producto_id: producto.id,
      se_vende_por: 'unidad',
      habia: -2,
      hay: 5,
    });
    await volvio(app, producto.id, 'Listo. Ahora hay 5.');
  });

  it('por kilo pide kilos y los lee en palabras', async () => {
    const papa = unProducto(30, { nombre: 'Papa amarilla', se_vende_por: 'kilo' });
    await abrirCorregir(servidor, papa);
    expect(encima().getByText('kilos')).toBeOnTheScreen();
    await escribirCuanto('2.5');
    expect(encima().getByText('2 kilos y 500 gramos')).toBeOnTheScreen();
    await tocable('Guardar: hay 2.5 kg');
    await enviar();
    expect(cuerpo(0)).toStrictEqual({
      producto_id: papa.id,
      se_vende_por: 'kilo',
      habia: 0,
      hay: 2500,
    });
  });

  it('CA-18 · vacío no vale', async () => {
    await abrirCorregir(servidor, VELA);
    await enviar();
    expect(encima().getByText(AVISO_DE_CANTIDAD.hayVacio)).toBeOnTheScreen();
    expect(enviados()).toEqual([]);
  });

  it.each([
    ['46, y la lista ya bajó', 46, 31_000],
    ['46', 46, 0],
    ['0, el mismo stock, y la lista ya bajó', 0, 31_000],
  ])('CA-22 · otro celular lo contó antes (%s): lo dice y pide el motivo', async (_, otro, ms) => {
    const app = await abrirCorregir(servidor, VELA);
    await escribirCuanto('40');
    servidor.otroCelularCuenta(VELA.id, otro);
    if (ms) await avanzar(ms);
    // No cambia sola: sigue siendo «Contar».
    expect(encima().getByText('Vela misionera · sin contar')).toBeOnTheScreen();
    sinMotivos();

    await enviar();
    expect(cuerpo(0)).not.toHaveProperty('motivo');
    expect(encima().getByText(parte('El stock cambió mientras contabas.'))).toBeOnTheScreen();
    expect(encima().getByText(parte(`Ahora la app dice ${otro}.`))).toBeOnTheScreen();
    expect(encima().queryByText(/La app decía/)).toBeNull();
    expect(encima().getByText('¿Por qué?')).toBeOnTheScreen();
    for (const [, texto] of MOTIVOS) expect(await elegida(texto)).toBe(false);
    expect(await cuantoEscrito()).toBe('40');
    expect(servidor.producto(VELA.id).stock).toBe(otro);

    await enviar();
    expect(encima().getByText(TXT.eligeMotivo)).toBeOnTheScreen();
    expect(enviados()).toHaveLength(1);

    await elegir('Conté y no coincidía');
    await enviar();
    expect(cuerpo(1)).toStrictEqual({
      producto_id: VELA.id,
      se_vende_por: 'unidad',
      habia: otro,
      hay: 40,
      motivo: 'conteo',
    });
    await volvio(app, VELA.id, 'Listo. Ahora hay 40.');
  });
});

describe('CA-20 · el producto que no está', () => {
  it('dice lo mismo que el detalle', async () => {
    guardarSesion();
    servidor.productos = [PAN];
    const app = await abrirEn(`/corregir/${uuid(123456)}`);
    expect(await screen.findByText(TXT.noEncontrado)).toBeOnTheScreen();
    expect(screen.queryByRole('button', { name: /^Guardar/ })).toBeNull();
    await tocar('Ver mis productos');
    await screen.findByText(PAN.nombre);
    expect(app.getPathname()).toBe('/productos');
    expect(enviados()).toEqual([]);
  });

  it('un enlace abre la hoja de uno guardado, y «Cerrar» sale de ella', async () => {
    guardarSesion();
    servidor.productos = [PAN];
    const app = await abrirEn(`/corregir/${PAN.id}`);
    expect(await screen.findByText('Pan francés · la app dice 46')).toBeOnTheScreen();
    await escribir('¿Cuánto hay de verdad?', '40');
    expect(await escrito('¿Cuánto hay de verdad?')).toBe('40');
    await tocar('Cerrar');
    await avanzar(500);
    expect(app.getPathname()).not.toMatch(/^\/corregir/);
    expect(enviados()).toEqual([]);
  });
});
