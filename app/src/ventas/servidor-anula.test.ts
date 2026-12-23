// El servidor simulado lista y anula (spec 009, CA-1 a CA-8 y CA-12; contrato/valores.md, «Al
// anular», «Qué vuelve», «De qué día se resta» y «La lista»). Todas las pruebas de la app dependen
// de que lo haga bien: aquí se le pide directo, sin el cliente ni nada de la app.
import type { DatosVenta, Producto, VentaDetalle, VentasDelDia } from '@mi-bodega/cliente';

import { prepararCelular, TOKEN, uuid } from '../acceso/tests/apoyo';
import { idDeVenta } from './tests/archivos';
import { AHORA, DIA_MS, datosDe, MINUTO, muchasVentas, yaVendida } from './tests/hechas';
import {
  CO_01_COMPLETO,
  efectivo,
  enviada,
  GASEOSA,
  LECHE,
  PAN,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  TIENDA_POR_KILO,
  VELA,
  YAPE,
} from './tests/ventas';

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
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function pedir<T>(ruta: string, cuerpo?: object): Promise<{ status: number; cuerpo: T }> {
  const respuesta = await fetch(`http://servidor.prueba/v1/ventas${ruta}`, {
    method: cuerpo ? 'PUT' : 'GET',
    headers: { authorization: `Bearer ${TOKEN}`, 'content-type': 'application/json' },
    body: cuerpo && JSON.stringify(cuerpo),
  });
  return { status: respuesta.status, cuerpo: (await respuesta.json()) as T };
}
const anular = (id: string, hora = Date.now()) =>
  pedir<{ venta: VentaDetalle; productos: Producto[] }>(`/${id}/anulacion`, { hora });
const listar = async (consulta = '') => (await pedir<VentasDelDia>(consulta)).cuerpo;
const alAnular = async (id: string) =>
  (await pedir<VentaDetalle>(`/${id}`)).cuerpo.lineas.map((l) =>
    l.modo === 'otro' ? null : l.al_anular,
  );
const queda = ({ id }: Producto) => {
  const { stock, contado } = servidor.producto(id);
  return [stock, contado];
};
const stocks = (...productos: Producto[]) => productos.map((p) => servidor.producto(p.id).stock);

const NO_EXISTE = { codigo: 'venta_no_existe', mensaje: 'Esa venta no está en tus cuentas.' };
const YA_ANULADA = {
  codigo: 'venta_ya_anulada',
  mensaje:
    'Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.',
};

describe('CA-1 y CA-2 · anular', () => {
  const vender = () => yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000) });
  const DEL_CO_01 = [LECHE, GASEOSA, PAPA_3, PAN];

  it('CO-01 vuelve entero, y la venta no cambia', async () => {
    const id = vender();
    expect(stocks(...DEL_CO_01)).toEqual([23, 21, 2429, 41]);
    const antes = servidor.ventas();
    const { status, cuerpo } = await anular(id, AHORA - 9 * MINUTO);
    expect(status).toBe(201);
    expect(cuerpo.venta).toEqual({
      id,
      hora: AHORA,
      lineas: [
        { modo: 'unidad', nombre: 'Leche Gloria 400 g', cantidad: 1, precio: 450, importe: 450, al_anular: 'vuelve' },
        { modo: 'unidad', nombre: 'Gaseosa 500 ml', cantidad: 3, precio: 300, importe: 900, al_anular: 'vuelve' },
        { modo: 'monto', nombre: 'Papa amarilla', gramos: 571, precio: 350, importe: 200, al_anular: 'vuelve' },
        { modo: 'unidad', nombre: 'Pan francés', cantidad: 5, precio: 30, importe: 150, al_anular: 'vuelve' },
      ],
      pago: { medio: 'efectivo', paga_con: 2000 },
      monto_exacto: 1700,
      redondeo: 0,
      total: 1700,
      anulada: AHORA,
    });
    expect(cuerpo.productos.map((p) => [p.id, p.stock])).toEqual([
      [LECHE.id, 24],
      [GASEOSA.id, 24],
      [PAPA_3.id, 3000],
      [PAN.id, 46],
    ]);
    expect(servidor.ventas()).toEqual(antes);
    expect(servidor.anulaciones()).toEqual([
      { venta: id, quien: 'este celular', en: AHORA, horaCelular: AHORA - 9 * MINUTO },
    ]);
    const libro = servidor.movimientos();
    expect(libro.filter((m) => m.tipo === 'anulacion')).toMatchObject(
      libro
        .filter((m) => m.tipo === 'venta')
        .map((m) => ({ anula: m.id, productoId: m.productoId, forma: m.forma, cantidad: -m.cantidad })),
    );
    expect(libro).toHaveLength(8);
    expect(servidor.violaciones).toEqual([]);
  });

  it('repetida: 200, con otra `hora` y sin mover nada', async () => {
    const id = vender();
    await anular(id);
    jest.setSystemTime(AHORA + MINUTO);
    const { status, cuerpo } = await anular(id);
    expect([status, cuerpo.venta.anulada]).toEqual([200, AHORA]);
    expect(stocks(...DEL_CO_01)).toEqual([24, 24, 3000, 46]);
    expect(servidor.anulaciones()).toHaveLength(1);
  });

  it('CA-21 · la anuló otro celular: 409', async () => {
    const id = vender();
    servidor.otroCelularAnula(id);
    await expect(anular(id)).resolves.toEqual({ status: 409, cuerpo: YA_ANULADA });
    expect(stocks(...DEL_CO_01)).toEqual([24, 24, 3000, 46]);
  });

  it('CA-12 · la venta anulada que llega otra vez da 200 y sigue anulada', async () => {
    const id = vender();
    await anular(id);
    const { status } = await pedir(`/${id}`, datosDe(1700, CO_01_COMPLETO, AHORA, efectivo(2000)));
    expect(status).toBe(200);
    expect(stocks(...DEL_CO_01)).toEqual([24, 24, 3000, 46]);
    expect((await pedir<VentaDetalle>(`/${id}`)).cuerpo.anulada).toBe(AHORA);
  });

  it('CA-8 · la que no existe da 404 en las tres rutas', async () => {
    vender();
    const otra = idDeVenta(99);
    for (const hacer of [pedir(`/${otra}`), anular(otra), pedir(`?despues_de=${otra}`)]) {
      await expect(hacer).resolves.toEqual({ status: 404, cuerpo: NO_EXISTE });
    }
  });
});

describe('CA-3 · «Qué vuelve», fila por fila', () => {
  const alKilo = (p: Producto) => servidor.otroCelular({ id: p.id, se_vende_por: 'kilo' });
  const aUnidad = (p: Producto) => servidor.otroCelular({ id: p.id, se_vende_por: 'unidad' });

  it.each<{
    que: string;
    vende: Pedida;
    producto: Producto;
    total: number;
    antesDeVender?: () => void;
    despues?: () => void;
    antes: [number, boolean];
    ahora: [number, boolean];
    dice: string;
  }>([
    { que: '1 leche', vende: [LECHE, 1], producto: LECHE, total: 450, antes: [23, true], ahora: [24, true], dice: 'vuelve' },
    { que: '677 g de papa', vende: ['a', PAPA_3, pesa(677)], producto: PAPA_3, total: 237, antes: [2323, true], ahora: [3000, true], dice: 'vuelve' },
    { que: '«2 soles» de papa', vende: ['a', PAPA_3, por(200)], producto: PAPA_3, total: 200, antes: [2429, true], ahora: [3000, true], dice: 'vuelve' },
    { que: 'la que entró con `forma_cambiada`', vende: [PAN, 4], producto: PAN, total: 120, antesDeVender: () => alKilo(PAN), antes: [0, false], ahora: [0, false], dice: 'no_vuelve' },
    { que: '4 panes, y el pan pasó a kilo', vende: [PAN, 4], producto: PAN, total: 120, despues: () => alKilo(PAN), antes: [0, false], ahora: [0, false], dice: 'no_vuelve' },
    { que: '677 g de papa, a unidad y de vuelta a kilo', vende: ['a', PAPA_3, pesa(677)], producto: PAPA_3, total: 237, despues: () => { aUnidad(PAPA_3); alKilo(PAPA_3); }, antes: [0, false], ahora: [677, false], dice: 'vuelve' },
    { que: '14 velas sin contar', vende: [VELA, 14], producto: VELA, total: 1400, antes: [-14, false], ahora: [0, false], dice: 'vuelve' },
    { que: 'lo mismo, y llegaron 50', vende: [VELA, 14], producto: VELA, total: 1400, despues: () => servidor.otroCelularRecibe(VELA.id, { cantidad: 50 }), antes: [50, true], ahora: [64, true], dice: 'vuelve' },
  ])('$que', async ({ vende, producto, total, antesDeVender, despues, antes, ahora, dice }) => {
    antesDeVender?.();
    const id = yaVendida(servidor, 1, total, [vende]);
    despues?.();
    expect(queda(producto)).toEqual(antes);
    expect(await alAnular(id)).toEqual([dice]);
    expect((await anular(id)).status).toBe(201);
    expect(queda(producto)).toEqual(ahora);
    expect(await alAnular(id)).toEqual([dice]);
  });

  it('2 y 1 leche en dos líneas; después se contaron 20: las dos avisan', async () => {
    const datos: DatosVenta = { ...datosDe(1350, []), lineas: [enviada(LECHE, 2), enviada(LECHE, 1)] };
    servidor.yaTenia(uuid(123), datos);
    servidor.otroCelularCuenta(LECHE.id, 20);
    expect(await alAnular(uuid(123))).toEqual(['vuelve_y_se_conto', 'vuelve_y_se_conto']);
    const { cuerpo } = await anular(uuid(123));
    expect(cuerpo.productos).toHaveLength(1);
    expect(queda(LECHE)).toEqual([23, true]);
    // Contar después de anular ya no cambia lo que pasó; contar antes de vender, tampoco.
    servidor.otroCelularCuenta(GASEOSA.id, 10);
    const otra = yaVendida(servidor, 2, 300, [[GASEOSA, 1]]);
    await anular(otra);
    servidor.otroCelularCuenta(GASEOSA.id, 12);
    expect(await alAnular(otra)).toEqual(['vuelve']);
  });

  it('solo «Otro monto»: nada vuelve y no lo dice', async () => {
    const id = yaVendida(servidor, 1, 150, [['a', 150]]);
    const { cuerpo } = await anular(id);
    expect(cuerpo.venta.lineas).toEqual([{ modo: 'otro', importe: 150 }]);
    expect(cuerpo.productos).toEqual([]);
    expect(servidor.movimientos()).toEqual([]);
  });
});

describe('CA-4 a CA-7 · la lista', () => {
  it('CA-5 · 3 ventas por S/ 20.80, y anulada la segunda, 2 por S/ 18.50', async () => {
    yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { hora: AHORA - 3 * MINUTO, pago: efectivo(2000) });
    const segunda = yaVendida(servidor, 2, 230, [['a', PAPA_3, pesa(677)]], {
      hora: AHORA - 2 * MINUTO,
      pago: efectivo(230),
    });
    yaVendida(servidor, 3, 150, [['a', 150]], { hora: AHORA - MINUTO, pago: YAPE });
    const dia = { dia: '2026-12-22', hoy: '2026-12-22', anterior: null, siguiente: null };
    const filas = [
      { id: idDeVenta(3), hora: AHORA - MINUTO, primero: 'Otro monto', lineas: 1, medio: 'yape_plin', total: 150, anulada: false },
      { id: segunda, hora: AHORA - 2 * MINUTO, primero: 'Papa amarilla', lineas: 1, medio: 'efectivo', total: 230, anulada: false },
      { id: idDeVenta(1), hora: AHORA - 3 * MINUTO, primero: 'Leche Gloria 400 g', lineas: 4, medio: 'efectivo', total: 1700, anulada: false },
    ];
    expect(await listar()).toEqual({
      ...dia,
      suma: { ventas: 3, vendido: 2080, anuladas: 0, anulado: 0 },
      ventas: filas,
      hay_mas: false,
    });
    await anular(segunda);
    expect(await listar()).toEqual({
      ...dia,
      suma: { ventas: 2, vendido: 1850, anuladas: 1, anulado: 230 },
      ventas: [filas[0], { ...filas[1], anulada: true }, filas[2]],
      hay_mas: false,
    });
  });

  it('CA-6 · 120 en páginas de 50, 50 y 20; 10 en el mismo instante', async () => {
    muchasVentas(servidor, 65, AHORA - 11_000);
    for (let n = 66; n <= 75; n += 1) {
      yaVendida(servidor, n, 100, [['otro', 100]], { hora: AHORA - 10_000 });
    }
    for (let n = 76; n <= 120; n += 1) {
      yaVendida(servidor, n, 100, [['otro', 100]], { hora: AHORA - 9_000 + n });
    }
    const paginas = [await listar()];
    while (paginas.at(-1)!.hay_mas) {
      const ultima = paginas.at(-1)!.ventas.at(-1)!.id;
      paginas.push(await listar(`?dia=2026-12-22&despues_de=${ultima}`));
      // Una atrasada que entra en medio no repite ni esconde otras.
      if (paginas.length === 2) {
        yaVendida(servidor, 500, 100, [['otro', 100]], { hora: AHORA - 1000 });
      }
    }
    expect(paginas.map((p) => p.ventas.length)).toEqual([50, 50, 20]);
    expect(paginas.map((p) => p.suma.vendido)).toEqual([12_000, 12_000, 12_100]);
    expect(paginas.flatMap((p) => p.ventas.map((v) => v.id))).toEqual(
      Array.from({ length: 120 }, (_, i) => idDeVenta(120 - i)),
    );
  });

  it('CA-4 y CA-7 · el día es el de Lima, y se saltan los días sin ventas', async () => {
    jest.setSystemTime(AHORA + 3 * DIA_MS);
    const tarde = yaVendida(servidor, 1, 100, [['otro', 100]], { hora: Date.parse('2026-12-23T04:59:59Z') });
    yaVendida(servidor, 2, 100, [['otro', 100]], { hora: Date.parse('2026-12-23T05:00:00Z') });
    yaVendida(servidor, 3, 100, [['otro', 100]], { hora: AHORA - 2 * DIA_MS });
    const vecinos = async (dia: string) => {
      const { ventas, anterior, siguiente } = await listar(`?dia=${dia}`);
      return [ventas.map((v) => v.id), anterior, siguiente];
    };
    expect(await vecinos('2026-12-19')).toEqual([[], null, '2026-12-20']);
    expect(await vecinos('2026-12-20')).toEqual([[idDeVenta(3)], null, '2026-12-22']);
    expect(await vecinos('2026-12-22')).toEqual([[tarde], '2026-12-20', '2026-12-23']);
    expect(await vecinos('2026-12-23')).toEqual([[idDeVenta(2)], '2026-12-22', '2026-12-25']);
    expect(await vecinos('2026-12-25')).toEqual([[], '2026-12-23', null]);
    expect(await vecinos('2027-01-01')).toEqual([[], '2026-12-23', null]);
    await anular(tarde);
    expect((await listar('?dia=2026-12-22')).suma).toEqual({ ventas: 0, vendido: 0, anuladas: 1, anulado: 100 });
    expect((await listar('?dia=2026-12-23')).suma.vendido).toBe(100);
  });

  it.each(['?dia=2026-02-29', '?dia=2026-2-3', '?dia=', '?dia=1969-12-31', '?despues_de=5'])(
    'CA-8 · %s: 400',
    async (consulta) => {
      expect((await pedir(consulta)).status).toBe(400);
    },
  );

  it('nota lo que no cumple el contrato', async () => {
    yaVendida(servidor, 1, 100, [['otro', 100]]);
    await listar('?dia=2026-2-3');
    await listar('?orden=costo');
    await pedir('/no-es-un-id');
    await pedir(`/${idDeVenta(1)}/anulacion`, { hora: -1, motivo: 'x' });
    const juntas = servidor.violaciones.join('\n');
    for (const falla of [/dia=2026-2-3/, /orden=costo/, /no es un UUID/, /anulacion: campos/, /: hora/]) {
      expect(juntas).toMatch(falla);
    }
  });
});
