// El servidor simulado cobra y anula (spec 011, CA-1 a CA-4, CA-7 a CA-12; contrato/valores.md,
// «Pagar», «Anular un pago», «Anular una venta fiada», «Qué redondeo se quita» y «La cuenta»).
// Todas las pruebas de la app dependen de que lo haga bien: aquí se le pide directo, sin el cliente
// ni nada de la app.
import type {
  Cliente,
  CuentaCliente,
  MedioDeCobro,
  PagoGuardado,
  VentaAnulada,
} from '@mi-bodega/cliente';
import { readFileSync } from 'node:fs';
import path from 'node:path';

import { MENSAJE, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { idDeVenta } from '../ventas/tests/archivos';
import { AHORA, datosDe, MINUTO } from '../ventas/tests/hechas';
import {
  CO_01_COMPLETO,
  fiadoA,
  GASEOSA,
  LECHE,
  PAN,
  PAPA_3,
  type Pedida,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, idDeCliente, LUCIA } from './tests/clientes';
import { idDePago } from './tests/pagos';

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
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type ConError = { codigo?: string; mensaje?: string };
async function pedir<T>(ruta: string, cuerpo?: object) {
  const respuesta = await fetch(`http://servidor.prueba/v1${ruta}`, {
    method: cuerpo ? 'PUT' : 'GET',
    headers: { authorization: `Bearer ${TOKEN}`, 'content-type': 'application/json' },
    body: cuerpo && JSON.stringify(cuerpo),
  });
  return { status: respuesta.status, cuerpo: (await respuesta.json()) as T & ConError };
}
const mandar = (n: number, a: Cliente, datos: object) =>
  pedir<PagoGuardado>(`/clientes/${a.id}/pagos/${idDePago(n)}`, datos);
const pagar = (n: number, a: Cliente, monto: number, medio: MedioDeCobro = 'efectivo') =>
  mandar(n, a, { monto, medio });
const anularPago = (n: number, cuerpo: object = {}) =>
  pedir<PagoGuardado>(`/dueno/pagos/${idDePago(n)}/anulacion`, cuerpo);
const fiar = (n: number, a: Cliente, total: number, pedidas: Pedida[]) =>
  pedir(`/ventas/${idDeVenta(n)}`, datosDe(total, pedidas, Date.now(), fiadoA(a)));
const anularVenta = (venta: string) =>
  pedir<VentaAnulada>(`/ventas/${venta}/anulacion`, { hora: Date.now() });
const cuenta = async (a: Cliente, consulta = '') =>
  (await pedir<CuentaCliente>(`/clientes/${a.id}/cuenta${consulta}`)).cuerpo;
const debe = (a: Cliente) => servidor.cliente(a.id).deuda;
const debiendo = (deuda: number) => {
  servidor.clientes = [{ ...CARMEN, deuda }, LUCIA];
};
/** Las filas del libro, sin los fiados: qué y cuánto. */
const filas = (a: Cliente) =>
  servidor.cuentas(a.id).filter((m) => m.tipo !== 'fiado').map((m) => [m.tipo, m.cambio]);

describe('pagar', () => {
  it('CA-2 · CO-06: 22.50, paga 10.00 y se lleva 17.00: 2250, 1250 y 2950', async () => {
    debiendo(0);
    await fiar(1, CARMEN, 2250, [[LECHE, 5]]);
    expect(debe(CARMEN)).toBe(2250);
    jest.setSystemTime(AHORA + MINUTO);
    await expect(pagar(1, CARMEN, 1000)).resolves.toEqual({
      status: 201,
      cuerpo: {
        pago: {
          id: idDePago(1),
          tipo: 'pago',
          hora: AHORA + MINUTO,
          cambio: -1000,
          venta_id: null,
          medio: 'efectivo',
          redondeo: 0,
          anulado: null,
        },
        cliente: { ...CARMEN, deuda: 1250, ultima_vez: AHORA + MINUTO, version: expect.any(Number) as number },
      },
    });
    await fiar(2, CARMEN, 1700, CO_01_COMPLETO);
    expect(debe(CARMEN)).toBe(2950);
    expect(servidor.violaciones).toEqual([]);
  });

  it.each<[debe: number, paga: number, medio: MedioDeCobro, queda: number, filas: object[]]>([
    [2250, 1000, 'efectivo', 1250, [['pago', -1000]]],
    [857, 850, 'efectivo', 0, [['pago', -850], ['redondeo', -7]]],
    [857, 850, 'yape_plin', 7, [['pago', -850]]],
    [857, 850, 'tarjeta', 7, [['pago', -850]]],
    [857, 857, 'yape_plin', 0, [['pago', -857]]],
    [857, 840, 'efectivo', 17, [['pago', -840]]],
  ])('CA-3 · debe %d y paga %d con %s: queda %d', async (habia, paga, medio, queda, salen) => {
    debiendo(habia);
    await expect(pagar(1, CARMEN, paga, medio)).resolves.toMatchObject({
      status: 201,
      cuerpo: { cliente: { deuda: queda } },
    });
    expect(debe(CARMEN)).toBe(queda);
    expect(filas(CARMEN)).toEqual(salen);
  });

  it('CA-3 · lo que no se acepta: 422 y 409, y no se guarda nada', async () => {
    debiendo(857);
    await expect(pagar(1, CARMEN, 857)).resolves.toEqual({
      status: 422,
      cuerpo: {
        codigo: 'pago_invalido',
        mensaje: 'Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57.',
      },
    });
    for (const monto of [0, -10]) {
      await expect(pagar(1, CARMEN, monto, 'tarjeta')).resolves.toMatchObject({ status: 422 });
    }
    await expect(pagar(1, CARMEN, 860)).resolves.toEqual({
      status: 409,
      cuerpo: {
        codigo: 'pago_mayor_que_la_deuda',
        mensaje: 'Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.',
        cliente: { ...CARMEN, deuda: 857 },
      },
    });
    debiendo(7);
    await expect(pagar(1, CARMEN, 10)).resolves.toMatchObject({ status: 409 });
    debiendo(-1000);
    await expect(pagar(1, CARMEN, 1, 'yape_plin')).resolves.toMatchObject({ status: 409 });
    expect(servidor.cuentas()).toEqual([]);
    expect(servidor.violaciones).toEqual([]);
  });

  it.each<[string, object]>([
    ['con decimales', { monto: 10.5, medio: 'yape_plin' }],
    ['fiado', { monto: 1000, medio: 'fiado' }],
    ['con un campo de más', { monto: 1000, medio: 'efectivo', deuda: 1250 }],
    ['sin medio', { monto: 1000 }],
  ])('CA-7 · %s: 400, y queda anotado como falta de la app', async (_, datos) => {
    await expect(mandar(1, CARMEN, datos)).resolves.toMatchObject({
      status: 400,
      cuerpo: { codigo: 'pedido_invalido' },
    });
    expect(servidor.violaciones.length).toBeGreaterThan(0);
    expect(servidor.cuentas()).toEqual([]);
  });

  it('CA-7 · a quien no existe, 404', async () => {
    const nadie = { ...CARMEN, id: idDeCliente(99) };
    await expect(pagar(1, nadie, 1000)).resolves.toEqual({
      status: 404,
      cuerpo: { codigo: 'cliente_no_existe', mensaje: 'Ese cliente no está en tu bodega.' },
    });
  });

  it('CA-4 · repetido: 200 y no resta; con otro monto, medio o cliente: 409', async () => {
    const primero = await pagar(1, CARMEN, 1000);
    jest.setSystemTime(AHORA + MINUTO);
    await expect(pagar(1, CARMEN, 1000)).resolves.toEqual({ status: 200, cuerpo: primero.cuerpo });
    const otros = [
      await pagar(1, CARMEN, 200),
      await pagar(1, CARMEN, 1000, 'tarjeta'),
      await pagar(1, LUCIA, 1000),
    ];
    expect(otros.map((o) => [o.status, o.cuerpo.codigo, o.cuerpo.cliente.id])).toEqual([
      [409, 'pago_ya_guardado', CARMEN.id],
      [409, 'pago_ya_guardado', CARMEN.id],
      [409, 'pago_ya_guardado', LUCIA.id],
    ]);
    expect(otros[0]!.cuerpo.mensaje).toBe(
      'El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.',
    );
    expect([debe(CARMEN), debe(LUCIA)]).toEqual([250, 820]);
  });

  it('CA-4 · el identificador de un fiado no sirve para un pago', async () => {
    servidor.otroCelularFia(CARMEN.id, 100);
    const [fila] = servidor.cuentas(CARMEN.id);
    await expect(
      pedir(`/clientes/${CARMEN.id}/pagos/${fila!.id}`, { monto: 100, medio: 'efectivo' }),
    ).resolves.toMatchObject({ status: 409, cuerpo: { codigo: 'pago_ya_guardado' } });
  });

  it('CA-21 · puede anotarlo y perder la respuesta', async () => {
    servidor.responder('registrar_pago', 'se_pierde');
    await expect(pagar(1, CARMEN, 1000)).rejects.toThrow('Network request failed');
    expect(debe(CARMEN)).toBe(250);
    await expect(pagar(1, CARMEN, 1000)).resolves.toMatchObject({ status: 200 });
    expect(filas(CARMEN)).toEqual([['pago', -1000]]);
  });

  type DePago = {
    regla: string;
    entrada: { medio: string; deuda: number; monto: number };
    esperado: { redondeo: number; queda: number } | null;
  };
  it('CA-1 · da lo mismo que los 24 vectores', async () => {
    const archivo = path.resolve(__dirname, '../../../vectores/calculo.json');
    const { casos } = JSON.parse(readFileSync(archivo, 'utf8')) as { casos: DePago[] };
    const pagos = casos.filter((c) => c.regla === 'pago');
    expect(pagos).toHaveLength(24);
    for (const [n, { entrada, esperado }] of pagos.entries()) {
      const { deuda, monto, medio } = entrada;
      debiendo(deuda);
      const { status, cuerpo } = await mandar(n, CARMEN, { monto, medio });
      const salio =
        status === 201 ? { redondeo: cuerpo.pago.redondeo, queda: cuerpo.cliente.deuda } : null;
      expect({ entrada, salio }).toEqual({ entrada, salio: esperado });
    }
  });
});

describe('anular un pago', () => {
  it('CA-8 · la deuda vuelve con su redondeo, y el pago sigue, con cuándo', async () => {
    debiendo(857);
    await pagar(1, CARMEN, 850);
    const pagado = servidor.cliente(CARMEN.id);
    jest.setSystemTime(AHORA + MINUTO);
    const anulado = {
      id: idDePago(1),
      tipo: 'pago',
      hora: AHORA,
      cambio: -850,
      venta_id: null,
      medio: 'efectivo',
      redondeo: 0,
      anulado: AHORA + MINUTO,
    };
    const cuerpo = {
      pago: anulado,
      // La última vez es la del pago: no sube por corregir un error.
      cliente: { ...pagado, deuda: 857, version: pagado.version + 1 },
    };
    await expect(anularPago(1)).resolves.toEqual({ status: 201, cuerpo });
    jest.setSystemTime(AHORA + 2 * MINUTO);
    await expect(anularPago(1)).resolves.toEqual({ status: 200, cuerpo });
    expect((await cuenta(CARMEN)).movimientos).toEqual([anulado]);
    // Repetir el pago no lo revive.
    await expect(pagar(1, CARMEN, 850)).resolves.toEqual({ status: 200, cuerpo });
  });

  it('CA-7 · el que no existe, un fiado o un redondeo: el mismo 404', async () => {
    debiendo(357);
    servidor.otroCelularFia(CARMEN.id, 500);
    await pagar(1, CARMEN, 850);
    const ajenos = servidor.cuentas(CARMEN.id).filter((m) => m.tipo !== 'pago').map((m) => m.id);
    expect(ajenos).toHaveLength(2);
    for (const id of [...ajenos, idDePago(99)]) {
      await expect(pedir(`/dueno/pagos/${id}/anulacion`, {})).resolves.toEqual({
        status: 404,
        cuerpo: { codigo: 'pago_no_existe', mensaje: 'Ese pago no está en tu bodega.' },
      });
    }
  });

  it('con algo en el cuerpo, 400', async () => {
    await pagar(1, CARMEN, 1000);
    await expect(anularPago(1, { hora: AHORA })).resolves.toMatchObject({ status: 400 });
    expect(servidor.violaciones).toHaveLength(1);
    expect(debe(CARMEN)).toBe(250);
  });
});

describe('CA-9 y CA-11 · anular una venta fiada', () => {
  const stocks = () => [LECHE, GASEOSA, PAN, PAPA_3].map(({ id }) => servidor.producto(id).stock);

  it('CO-07 · Lucía: 17.00, paga 10.00, se anula y quedan 10.00 a favor; con 12.00 más, debe 2.00', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: 0, ultima_vez: null }];
    const antes = stocks();
    await fiar(1, LUCIA, 1700, CO_01_COMPLETO);
    await pagar(1, LUCIA, 1000);
    expect(debe(LUCIA)).toBe(700);
    await expect(anularVenta(idDeVenta(1))).resolves.toMatchObject({
      status: 201,
      cuerpo: { venta: { id: idDeVenta(1), anulada: AHORA }, cliente: { id: LUCIA.id, deuda: -1000 } },
    });
    expect(stocks()).toEqual(antes);
    // Repetida, 200 con el cliente; y el envío repetido no mueve la deuda.
    await expect(anularVenta(idDeVenta(1))).resolves.toMatchObject({
      status: 200,
      cuerpo: { cliente: { deuda: -1000 } },
    });
    await fiar(1, LUCIA, 1700, CO_01_COMPLETO);
    expect(debe(LUCIA)).toBe(-1000);
    await fiar(2, LUCIA, 1200, [[GASEOSA, 4]]);
    expect(debe(LUCIA)).toBe(200);
    expect((await cuenta(LUCIA)).movimientos.map((m) => [m.cambio, m.anulado != null])).toEqual(
      expect.arrayContaining([[1700, true], [-1000, false], [1200, false]]),
    );
    expect(servidor.violaciones).toEqual([]);
  });

  it('CA-16 · en otro medio la respuesta no dice nada de un cliente', async () => {
    await pedir(`/ventas/${idDeVenta(1)}`, datosDe(450, [[LECHE, 1]], AHORA, YAPE));
    const { cuerpo } = await anularVenta(idDeVenta(1));
    expect(Object.keys(cuerpo)).toEqual(['venta', 'productos']);
  });

  it('la que anuló otro celular: 409, y la deuda baja una vez', async () => {
    const venta = servidor.otroCelularFia(CARMEN.id, 500);
    servidor.otroCelularAnula(venta);
    await expect(anularVenta(venta)).resolves.toMatchObject({
      status: 409,
      cuerpo: { codigo: 'venta_ya_anulada', mensaje: MENSAJE.ventaYaAnulada },
    });
    expect(debe(CARMEN)).toBe(1250);
  });
});

describe('CA-10 · «Qué redondeo se quita», fila por fila', () => {
  const fia = (monto: number) => servidor.otroCelularFia(CARMEN.id, monto);
  const paga = (monto: number, medio?: MedioDeCobro) =>
    servidor.otroCelularPaga(CARMEN.id, monto, medio);
  const anulaVenta = (venta: string) => servidor.otroCelularAnula(venta);
  const anulaPago = (pago: string) => servidor.otroCelularAnulaPago(pago);

  it.each<[string, () => void, number]>([
    [
      'fiado 8.57 y pagó 8.50; se anula el fiado',
      () => {
        const venta = fia(857);
        paga(850);
        anulaVenta(venta);
      },
      -850,
    ],
    [
      'lo mismo; se anula el pago',
      () => {
        fia(857);
        anulaPago(paga(850));
      },
      857,
    ],
    [
      'fiados 5.00 y 3.57 y pagó 8.50; se anula el de 5.00',
      () => {
        const venta = fia(500);
        fia(357);
        paga(850);
        anulaVenta(venta);
      },
      -493,
    ],
    [
      'lo mismo; se anulan los dos',
      () => {
        const ventas = [fia(500), fia(357)];
        paga(850);
        ventas.forEach(anulaVenta);
      },
      -850,
    ],
    [
      'fiado 8.57, pagó 8.50, fiado 10.00; se anula el de 8.57',
      () => {
        const venta = fia(857);
        paga(850);
        fia(1000);
        anulaVenta(venta);
      },
      150,
    ],
    [
      'fiado 8.57 pagado con Yape; fiado 5.03, pagó 5.00; se anula el de 8.57',
      () => {
        const venta = fia(857);
        paga(857, 'yape_plin');
        fia(503);
        paga(500);
        anulaVenta(venta);
      },
      -857,
    ],
    [
      'fiado 8.57, pagó 5.00 con Yape y 3.50 en efectivo; se anula el de 5.00',
      () => {
        fia(857);
        const pago = paga(500, 'yape_plin');
        paga(350);
        anulaPago(pago);
      },
      507,
    ],
  ])('%s', (_, pasa, queda) => {
    debiendo(0);
    pasa();
    expect(debe(CARMEN)).toBe(queda);
  });

  it('lo perdonado nunca pasa de lo fiado: debe 8.57, 3.54 y a favor 5.00, no 5.03', () => {
    debiendo(0);
    const uno = fia(857);
    const pago = paga(850);
    const otro = fia(503);
    paga(500);
    anulaPago(pago);
    expect(debe(CARMEN)).toBe(857);
    anulaVenta(otro);
    expect(debe(CARMEN)).toBe(354);
    anulaVenta(uno);
    expect(debe(CARMEN)).toBe(-500);
  });

  it('CA-12 · la cuenta sumada da la deuda, con lo que ya tenía antes de su primer movimiento', async () => {
    debiendo(300);
    const venta = fia(557);
    const pago = paga(850);
    expect(debe(CARMEN)).toBe(0);
    anulaPago(pago);
    expect(debe(CARMEN)).toBe(857);
    paga(850);
    anulaVenta(venta);
    // 3.00 que ya debía, menos 8.50; el redondeo se fue con el fiado.
    expect(debe(CARMEN)).toBe(-550);
    const valen = (await cuenta(CARMEN)).movimientos.filter((m) => m.anulado == null);
    expect(valen.map((m) => [m.cambio, m.redondeo])).toEqual([[-850, 0]]);
  });
});

it('CA-12 · 60 fiados y 60 pagos llegan en 50, 50 y 20; un redondeo no sale suelto', async () => {
  debiendo(0);
  for (let i = 0; i < 60; i += 1) {
    jest.setSystemTime(AHORA + i * MINUTO);
    servidor.otroCelularFia(CARMEN.id, 107);
    servidor.otroCelularPaga(CARMEN.id, 100);
  }
  expect(debe(CARMEN)).toBe(0);
  const una = await cuenta(CARMEN);
  const dos = await cuenta(CARMEN, `?despues_de=${una.movimientos.at(-1)!.id}`);
  const tres = await cuenta(CARMEN, `?despues_de=${dos.movimientos.at(-1)!.id}`);
  const paginas = [una, dos, tres];
  expect(paginas.map((p) => [p.movimientos.length, p.hay_mas])).toEqual([
    [50, true], [50, true], [20, false],
  ]);
  const todos = paginas.flatMap((p) => p.movimientos);
  expect(new Set(todos.map((m) => m.id)).size).toBe(120);
  expect(todos.filter((m) => m.tipo === 'pago').every((m) => m.redondeo === 7)).toBe(true);
  const redondeo = servidor.cuentas(CARMEN.id).find((m) => m.tipo === 'redondeo')!;
  await expect(
    pedir(`/clientes/${CARMEN.id}/cuenta?despues_de=${redondeo.id}`),
  ).resolves.toMatchObject({ status: 404, cuerpo: { codigo: 'cliente_no_existe' } });
});
