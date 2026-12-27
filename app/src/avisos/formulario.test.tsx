// El mínimo y la fecha en «Producto nuevo» y «Editar» (spec 017: CA-13, CA-14, CA-16, CA-12 y la
// parte de la app de CA-1; contrato/valores.md).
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
  tocable,
  tocablesChicos,
  tocar,
} from '../acceso/tests/apoyo';
import {
  medidasDeSiempre,
  medirDe,
  saleElTeclado,
} from '../clientes/tests/pantallas';
import { elTexto, noSeVenJuntos, seDesplazo } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { abrirEdicion, abrirNuevo, elegir } from '../productos/tests/pantallas';
import { cuerpoDe, textos } from '../productos/tests/stock';
import { irA } from '../ventas/tests/ventas';
import { GASEOSA, PAPA } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let enfocadas: string[];
beforeEach(() => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  enfocadas = [];
  jest
    .spyOn(TextInput.prototype as unknown as { focus: () => void }, 'focus')
    .mockImplementation(function (this: { props: { accessibilityLabel: string } }) {
      enfocadas.push(this.props.accessibilityLabel);
    });
});
afterEach(async () => {
  await cerrarApp();
  medidasDeSiempre();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const MINIMO = 'Avísame cuando queden (opcional)';
const SIN_MINIMO = 'Si lo dejas vacío, te avisa cuando se acabe.';
const ANIO_ASI = 'Escribe el año así: 2027';
const MIN_CERO = 'Escribe 1 o más, o déjalo vacío.';
const PRODUCTO: Producto = { ...GASEOSA, stock: 24, minimo: undefined, precio: 300 };

const guardar = async () => {
  await tocar('Guardar producto');
  await avanzar(500);
};
const enviados = () => servidor.de('guardar_producto_dueno').map(cuerpoDe) as { datos: object }[];
const elGuardado = () => (servidor.productos as Producto[]).find((p) => p.id === PRODUCTO.id)!;
async function fecha(dia: string, mes: string, anio: string) {
  await escribir('Día', dia);
  await escribir('Mes', mes);
  await escribir('Año', anio);
}
const seLee = () => textos().map((t) => t.replace(/\u00a0/g, ' '));
const entendido = () => seLee().filter((t) => /^Venc(e|ió) /.test(t));

describe('CA-13 · la fecha en el formulario', () => {
  it('lo entendido sale mientras se escribe; «20» solo no dice nada', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    await fecha('24', '12', '20');
    expect(entendido()).toEqual([]);
    expect(avisos()).toEqual([]);
    await escribir('Año', '202');
    expect(entendido()).toEqual([]);
    await escribir('Año', '2026');
    expect(entendido()).toEqual(['Vence el 24 de diciembre de 2026, en 2 días.']);
    await fecha('', '3', '27');
    expect(entendido()).toEqual(['Vence el 31 de marzo de 2027, en 99 días.']);
    await fecha('21', '12', '26');
    expect(entendido()).toEqual(['Venció ayer, 21 de diciembre de 2026.']);
  });

  it.each([
    ['24', '12', '20', ANIO_ASI, 'Año'],
    ['24', '12', '', ANIO_ASI, 'Año'],
    ['24', '', '26', 'Escribe el mes y el año. Si no dice el día, déjalo vacío.', 'Mes'],
    ['29', '2', '2027', 'Ese día no existe. Revísalo.', 'Día'],
    ['24', '13', '26', 'El mes va del 1 al 12.', 'Mes'],
    ['1', '1', '2100', 'Revisa el año.', 'Año'],
  ])(
    'con «%s» «%s» «%s» no guarda: «%s», y el cursor va a «%s»',
    async (dia, mes, anio, aviso, casilla) => {
      await abrirEdicion(servidor, PRODUCTO);
      await fecha(dia, mes, anio);
      expect(avisos()).toEqual([]);
      await guardar();
      expect(avisos()).toEqual([aviso]);
      expect(enfocadas.at(-1)).toBe(casilla);
      expect(enviados()).toEqual([]);
      await escribir('Año', `${anio}1`.slice(0, 4));
      expect(avisos()).toEqual([]);
    },
  );
});

describe('CA-14 y CA-1 · el mínimo', () => {
  it('el nuevo guarda mínimo y fecha, y al editarlo están escritos', async () => {
    await abrirNuevo(servidor, []);
    await escribir('Nombre', 'Gaseosa inventada');
    await escribir('Precio de venta', '3');
    await escribir(MINIMO, '5');
    await fecha('24', '12', '26');
    await guardar();
    expect(enviados()[0]!.datos).toMatchObject({ minimo: 5, vence: '2026-12-24' });
    expect(servidor.productos).toEqual([
      expect.objectContaining({ minimo: 5, vence: '2026-12-24' }),
    ]);
    expect(seLee()).toContain('Vence el 24 de diciembre de 2026');
    await tocar('Editar producto');
    await avanzar(500);
    expect(await escrito(MINIMO)).toBe('5');
    expect([await escrito('Día'), await escrito('Mes'), await escrito('Año')]).toEqual([
      '24', '12', '2026',
    ]);
  });

  it('vacíos no viajan, y vaciar los que tenía los borra', async () => {
    const lleno = { ...PRODUCTO, minimo: 5, vence: '2026-12-24' };
    await abrirEdicion(servidor, lleno);
    await escribir(MINIMO, '');
    await fecha('', '', '');
    await guardar();
    expect(Object.keys(enviados()[0]!.datos).sort()).toEqual(
      ['codigo', 'edicion', 'nombre', 'precio', 'se_vende_por'],
    );
    expect(elGuardado()).not.toHaveProperty('minimo');
    expect(elGuardado()).not.toHaveProperty('vence');
  });

  it('por kilo se escribe en kilos y viaja en gramos', async () => {
    await abrirEdicion(servidor, { ...PAPA, minimo: 3000 });
    expect(await escrito(MINIMO)).toBe('3');
    expect(seLee()).toContain('kilos');
    await escribir(MINIMO, '2.5');
    await guardar();
    expect(enviados()[0]!.datos).toMatchObject({ minimo: 2500 });
  });

  it('la ayuda sale solo con la casilla vacía', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    expect(seLee()).toContain(SIN_MINIMO);
    await escribir(MINIMO, '4');
    expect(seLee()).not.toContain(SIN_MINIMO);
  });

  it.each([
    [PRODUCTO, '0', MIN_CERO],
    [PRODUCTO, '2.5', 'Escribe un número entero, sin puntos ni comas. Así: 12'],
    [PRODUCTO, '100000', 'Lo más que puedes anotar es 99999.'],
    [PAPA, '0', 'Escribe más de 0, o déjalo vacío.'],
    [PAPA, 'mucho', 'Escribe los kilos con números. Medio kilo es 0.5'],
    [PAPA, '10000', 'Lo más que puedes anotar es 9999.999 kilos.'],
  ])('%# · «%s» no guarda y avisa', async (producto, texto, aviso) => {
    await abrirEdicion(servidor, producto);
    await escribir(MINIMO, texto);
    await guardar();
    expect(avisos()).toEqual([aviso]);
    expect(enfocadas.at(-1)).toBe(MINIMO);
    expect(enviados()).toEqual([]);
  });

  it('al pasar a kilo, o volver, la casilla se vacía y lo dice; tocar la misma no', async () => {
    await abrirEdicion(servidor, { ...PRODUCTO, minimo: 5 });
    await elegir('Por unidad');
    expect(await escrito(MINIMO)).toBe('5');
    await elegir('Por kilo');
    expect(await escrito(MINIMO)).toBe('');
    expect(seLee()).toContain('Escribe otra vez con cuántos kilos te avisa.');
    await escribir(MINIMO, '2');
    expect(seLee()).not.toContain('Escribe otra vez con cuántos kilos te avisa.');
    await elegir('Por unidad');
    expect(await escrito(MINIMO)).toBe('');
    expect(seLee()).toContain('Escribe otra vez con cuántas unidades te avisa.');
  });

  it.each([
    [{ minimo: 5, vence: '2026-12-24' }, ', avisa con 5, vence el 24 de diciembre de 2026'],
    [{ minimo: 5 }, ', avisa con 5'],
    [{ vence: '2026-12-24' }, ', vence el 24 de diciembre de 2026'],
    [{}, ''],
  ])('si otro celular cambió el producto, el aviso dice %j', async (ahora, dicho) => {
    await abrirEdicion(servidor, PRODUCTO);
    servidor.productos = [{ ...PRODUCTO, ...ahora, precio: 400, edicion: 2 }];
    await escribir('Precio de venta', '3.50');
    await guardar();
    expect(seLee()).toContain(`Ahora está así: Gaseosa 500 ml, por unidad, S/ 4.00${dicho}.`);
  });

  it('por kilo, «avisa con 2.5 kg»', async () => {
    await abrirEdicion(servidor, PAPA);
    servidor.productos = [{ ...PAPA, minimo: 2500, precio: 400, edicion: 2 }];
    await escribir('Precio del kilo', '3.60');
    await guardar();
    expect(seLee().join(' ')).toContain(', S/ 4.00, avisa con 2.5 kg.');
  });
});

describe('el orden de los avisos si fallan el mínimo y la fecha', () => {
  it('primero el mínimo; corregido, la fecha, sin el del mínimo pegado; y al fin guarda', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    await escribir(MINIMO, '0');
    await fecha('31', '4', '27');
    await guardar();
    expect(avisos()).toEqual([MIN_CERO]);
    await escribir(MINIMO, '3');
    expect(avisos()).toEqual([]);
    await guardar();
    expect(avisos()).toEqual(['Ese día no existe. Revísalo.']);
    await escribir('Día', '30');
    expect(avisos()).toEqual([]);
    await guardar();
    expect(enviados().map((e) => e.datos)).toEqual([
      expect.objectContaining({ minimo: 3, vence: '2027-04-30' }),
    ]);
  });

  it('corregida la fecha, el del mínimo no se queda: sale solo lo que sigue mal', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    await escribir(MINIMO, '0');
    await fecha('31', '4', '27');
    await guardar();
    await escribir('Día', '30');
    expect(avisos()).toEqual([]);
    await guardar();
    expect(avisos()).toEqual([MIN_CERO]);
  });

  it('el aviso de «cambió» no se queda junto al de la fecha', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    servidor.productos = [{ ...PRODUCTO, precio: 400, edicion: 2 }];
    await escribir('Precio de venta', '3.50');
    await guardar();
    expect(avisos()).toHaveLength(1);
    await fecha('31', '4', '27');
    await guardar();
    expect(avisos()).toEqual(['Ese día no existe. Revísalo.']);
  });

  it('con la fecha avisada, romper el mínimo suma el suyo y corregirlo lo quita', async () => {
    await abrirEdicion(servidor, PRODUCTO);
    await fecha('31', '4', '27');
    await guardar();
    await escribir(MINIMO, '0');
    await guardar();
    // La fecha sigue mal: su aviso puede seguir, y el del mínimo sale.
    expect(avisos()).toContain(MIN_CERO);
    await escribir(MINIMO, '3');
    expect(avisos()).toEqual(['Ese día no existe. Revísalo.']);
    await escribir('Día', '30');
    expect(avisos()).toEqual([]);
  });
});

describe('CA-12 · sin internet, el formulario dice que lo necesita', () => {
  it('se escriben los dos datos, el botón está apagado y no se envía nada', async () => {
    servidor.responder('ver_producto_dueno', 'sin_conexion', 'sin_conexion');
    await abrirEdicion(servidor, PRODUCTO);
    servidor.cortado = true;
    await avanzar(31_000);
    await escribir(MINIMO, '5');
    await fecha('24', '12', '26');
    expect(seLee()).toContain('Necesitas internet para guardar.');
    expect(entendido()).toEqual(['Vence el 24 de diciembre de 2026, en 2 días.']);
    await fireEvent.press(screen.getByRole('button', { name: 'Guardar producto' }));
    await avanzar(500);
    expect(enviados()).toEqual([]);
  });
});

describe('CA-16 · a 360 × 640 con el teclado abierto', () => {
  it.each([
    ['la fecha', 'Año', ANIO_ASI, async () => fecha('24', '12', '20')],
    ['el mínimo', MINIMO, MIN_CERO, async () => escribir(MINIMO, '0')],
  ])('se ven la casilla de %s, su aviso y el botón', async (_, casilla, aviso, llenar) => {
    medirDe(360, 640);
    const bajo = seDesplazo();
    await abrirEdicion(servidor, PRODUCTO);
    await saleElTeclado(280);
    await llenar();
    await tocar('Guardar producto');
    await avanzar(500);
    expect(enfocadas.at(-1)).toBe(casilla);
    expect(
      noSeVenJuntos(
        // Al enfocar una casilla el sistema la trae a la vista; el final lo pone la app.
        casilla === MINIMO ? () => true : bajo,
        await campo(casilla),
        await elTexto(aviso),
        await tocable('Guardar producto'),
      ),
    ).toEqual([]);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
  });
});
