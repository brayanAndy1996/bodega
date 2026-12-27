// La fecha en «Llegó mercadería» y en «Detalle» (spec 017: CA-8, CA-12, CA-13, CA-16 y la parte de
// la app de CA-3 y CA-4; contrato/valores.md).
import type { Producto } from '@mi-bodega/cliente';
import { fireEvent, screen } from 'expo-router/testing-library';
import { TextInput } from 'react-native';

import {
  avanzar,
  avisos,
  campo,
  escribir,
  escrito,
  letrasChicas,
  prepararCelular,
  tocablesChicos,
  tocar,
} from '../acceso/tests/apoyo';
import { medidasDeSiempre, medirDe, saleElTeclado } from '../clientes/tests/pantallas';
import { elTexto, noSeVenJuntos, seDesplazo } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { abrirDetalle } from '../productos/tests/pantallas';
import {
  abrirLlegada,
  botonDeHoja,
  cuerpoDe,
  enviar,
  escribirCuanto,
  enRojo,
  idDeRuta,
  perderRespuesta,
  textos,
  TXT as STOCK,
} from '../productos/tests/stock';
import { irA } from '../ventas/tests/ventas';
import { GASEOSA } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  medidasDeSiempre();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const TITULO = '¿Cuándo vence lo que llegó? (opcional)';
const YA_TIENE =
  'Lo que ya tienes vence el 24 de diciembre de 2026. Te avisará por lo que venza primero.';
const SE_ACABO =
  'Lo que vencía el 24 de diciembre de 2026 ya se acabó. Escribe la fecha de lo nuevo.';
const CON_FECHA: Producto = {
  ...GASEOSA, minimo: undefined, stock: 46, vence: '2026-12-24', precio: 300,
};

async function fecha(dia: string, mes: string, anio: string) {
  await escribir('Día', dia);
  await escribir('Mes', mes);
  await escribir('Año', anio);
}
const seLee = () => textos().map((t) => t.replace(/\u00a0/g, ' '));
const ahora = () => (servidor.productos as Producto[])[0]!;
const pedidos = () => servidor.de('recibir_mercaderia_dueno');
const llegadas = () =>
  pedidos().map((p) => ({
    id: idDeRuta(p),
    vence: (cuerpoDe(p) as { llegada: { vence?: string } }).llegada.vence,
  }));
const casillas = async () => [await escrito('Día'), await escrito('Mes'), await escrito('Año')];

describe('CA-13 · lo que se sabe antes de escribir', () => {
  it.each([
    ['queda algo', {}, YA_TIENE],
    ['se acabó', { stock: 0 }, SE_ACABO],
    ['sin contar en 0', { stock: 0, contado: false }, YA_TIENE],
  ])('%s', async (_, cambios, texto) => {
    await abrirLlegada(servidor, { ...CON_FECHA, ...cambios });
    const todo = seLee();
    expect(todo).toContain(TITULO);
    expect(todo).toContain(texto);
    expect(todo.indexOf(texto)).toBeLessThan(todo.indexOf('Día'));
  });

  it('sin fecha anterior no dice ninguno', async () => {
    await abrirLlegada(servidor, { ...CON_FECHA, vence: undefined });
    expect(seLee().filter((t) => t === YA_TIENE || t === SE_ACABO)).toEqual([]);
    expect(await casillas()).toEqual(['', '', '']);
  });

  it('con la fecha mal no suma, avisa al tocar y el aviso se va al escribir', async () => {
    await abrirLlegada(servidor, CON_FECHA);
    await escribirCuanto('2');
    await fecha('10', '1', '20');
    expect(avisos()).toEqual([]);
    expect(seLee().filter((t) => t.startsWith('Vence el '))).toEqual([]);
    await enviar();
    expect(avisos()).toEqual(['Escribe el año así: 2027']);
    expect(pedidos()).toEqual([]);
    await escribir('Año', '2027');
    expect(avisos()).toEqual([]);
    expect(seLee()).toContain('Vence el 10 de enero de 2027, en 19 días.');
  });
});

describe('CA-3 y CA-4 en la app · la fecha que viaja', () => {
  it.each([
    ['más lejana: se queda la de antes', {}, ['10', '1', '27'], '2027-01-10', '2026-12-24'],
    ['más próxima', { vence: '2027-01-10' }, ['24', '12', '26'], '2026-12-24', '2026-12-24'],
    ['se había acabado', { stock: 0 }, ['10', '1', '27'], '2027-01-10', '2027-01-10'],
    ['sin escribir nada', {}, ['', '', ''], undefined, '2026-12-24'],
    ['se había acabado y no se escribe', { stock: 0 }, ['', '', ''], undefined, undefined],
  ] as const)('%s', async (_, cambios, [dia, mes, anio], viaja, queda) => {
    await abrirLlegada(servidor, { ...CON_FECHA, ...cambios });
    await escribirCuanto('2');
    await fecha(dia, mes, anio);
    await enviar();
    expect(llegadas().map((l) => l.vence)).toEqual([viaja]);
    expect(ahora().vence).toBe(queda);
  });

  it('sin respuesta, repetir manda el mismo id y la misma fecha, y suma una sola vez', async () => {
    await abrirLlegada(servidor, CON_FECHA);
    await escribirCuanto('2');
    await fecha('10', '1', '27');
    perderRespuesta('llegadas');
    await enviar();
    expect(avisos()).toEqual([STOCK.sinRespuesta]);
    expect(await casillas()).toEqual(['10', '1', '27']);
    await enviar();
    const enviadas = llegadas();
    expect(enviadas).toHaveLength(2);
    expect(enviadas[1]).toEqual(enviadas[0]);
    expect(enviadas[0]!.vence).toBe('2027-01-10');
    expect(ahora().stock).toBe(48);
    expect(seLee().join(' ')).toContain('Ya estaba guardado de antes.');
  });

  it('cerrando la hoja sin respuesta, al volver están las casillas y viaja lo mismo', async () => {
    await abrirLlegada(servidor, CON_FECHA);
    await escribirCuanto('2');
    await fecha('10', '1', '27');
    perderRespuesta('llegadas');
    await enviar();
    await tocar('Cerrar');
    await avanzar(500);
    await tocar('Llegó más');
    await avanzar(500);
    expect(await casillas()).toEqual(['10', '1', '27']);
    await enviar();
    const enviadas = llegadas();
    expect(enviadas[1]).toEqual(enviadas[0]);
    expect(ahora().stock).toBe(48);
  });

  it('cambiar la fecha después de quedar sin respuesta dice que ya estaba guardado', async () => {
    await abrirLlegada(servidor, CON_FECHA);
    await escribirCuanto('2');
    await fecha('10', '1', '27');
    perderRespuesta('llegadas');
    await enviar();
    await escribir('Día', '11');
    await enviar();
    expect(seLee().join(' ')).toContain('Esto ya se había guardado antes de que lo cambiaras.');
    expect(ahora().stock).toBe(48);
  });
});

describe('CA-12 · sin internet, recibir dice que lo necesita', () => {
  it('se escribe la fecha, el botón está apagado y no se envía nada', async () => {
    await abrirDetalle(servidor, CON_FECHA);
    servidor.cortado = true;
    await tocar('Llegó más');
    await campo('¿Cuánto llegó?');
    await avanzar(1000);
    await escribirCuanto('2');
    await fecha('10', '1', '27');
    expect(seLee()).toContain(STOCK.necesitaInternet);
    await fireEvent.press(await botonDeHoja());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
  });
});

describe('CA-16 · «Llegó mercadería» a 360 × 640 con el teclado abierto', () => {
  it('se ven la casilla de la fecha, su aviso y el botón', async () => {
    medirDe(360, 640);
    const bajo = seDesplazo();
    const foco = jest.spyOn(TextInput.prototype as unknown as { focus: () => void }, 'focus');
    await abrirLlegada(servidor, { ...CON_FECHA, stock: 0 });
    await saleElTeclado(280);
    await escribirCuanto('2');
    await fecha('10', '1', '20');
    await enviar();
    expect(foco).toHaveBeenCalled();
    expect(
      noSeVenJuntos(
        bajo,
        await campo('Año'),
        await elTexto('Escribe el año así: 2027'),
        await botonDeHoja(),
      ),
    ).toEqual([]);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
  });
});

describe('CA-8 · la fecha en «Detalle»', () => {
  it.each([
    ['2026-12-24', 'Vence el 24 de diciembre de 2026', false],
    ['2026-12-22', 'Vence el 22 de diciembre de 2026', false],
    ['2026-12-21', 'Venció el 21 de diciembre de 2026', true],
  ])('%s: «%s»', async (vence, texto, rojo) => {
    await abrirDetalle(servidor, { ...CON_FECHA, vence });
    expect(seLee()).toContain(texto);
    expect(enRojo().map((t) => t.replace(/\u00a0/g, ' ')).includes(texto)).toBe(rojo);
  });

  it('sin fecha no dice nada', async () => {
    await abrirDetalle(servidor, { ...CON_FECHA, vence: undefined });
    expect(screen.queryByText(/^Venc/)).toBeNull();
  });
});
