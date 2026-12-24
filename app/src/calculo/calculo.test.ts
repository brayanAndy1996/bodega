import { readFileSync } from 'node:fs';
import path from 'node:path';

import {
  centimos,
  costoDe,
  cuentaDe,
  gramos,
  lineaPorMonto,
  lineaPorPeso,
  porMonto,
  porPeso,
  porUnidad,
  redondeoEfectivo,
  saldo,
  type Centimos,
  type Medio,
} from '.';
import { deudaConPagos } from '../clientes/tests/pagos';

type Campos = Record<string, number>;
/** Las reglas `venta`, `venta_mixta` y `pago` son las únicas que no llevan solo números. */
type EntradaVenta = { medio: Medio; lineas: [cantidad: number, precio: number][] };
/** Una línea de `venta_mixta`: como viaja y sin producto (spec 008). */
type LineaMixta =
  | { modo: 'unidad'; cantidad: number; precio: number }
  | { modo: 'peso'; gramos: number; precio: number }
  | { modo: 'monto'; monto: number; precio: number }
  | { modo: 'otro'; monto: number };
type EntradaMixta = { medio: Medio; lineas: LineaMixta[] };
/** Spec 011: `deuda` y `monto` pueden venir bajo cero. */
type EntradaPago = { medio: Medio; deuda: number; monto: number };
type Caso = {
  id: string;
  regla: string;
  entrada: Campos | EntradaVenta | EntradaMixta | EntradaPago;
  /**
   * Nulo: con esos datos no hay resultado, y la función lanza `RangeError` (spec 008). En `pago`,
   * ese pago no se acepta (spec 011).
   */
  esperado: Record<string, unknown> | null;
};

// Las rutas relativas se cuentan desde app/.
const archivo = path.resolve(__dirname, '../..', (process.env.VECTORES as string | undefined) || '../vectores/calculo.json');
const { formato, casos } = JSON.parse(readFileSync(archivo, 'utf8')) as {
  formato: number;
  casos: Caso[];
};

function campo(campos: Campos, nombre: string): number {
  const valor = campos[nombre];
  if (valor === undefined) throw new Error(`Falta el campo «${nombre}»`);
  return valor;
}

function venta({ medio, lineas }: EntradaVenta): Campos {
  const importes = lineas.map(([cantidad, precio]) => porUnidad(cantidad, centimos(precio)));
  const { montoExacto, redondeo, total } = cuentaDe(importes, medio);
  return { monto_exacto: montoExacto, redondeo, total };
}

/** El importe y los gramos de una línea; `null` si no pesa. */
function cuentaDeLinea(linea: LineaMixta): [importe: unknown, gramos: unknown] {
  switch (linea.modo) {
    case 'unidad':
      return [porUnidad(linea.cantidad, centimos(linea.precio)), null];
    case 'peso':
      return [lineaPorPeso(gramos(linea.gramos), centimos(linea.precio)), linea.gramos];
    case 'monto':
      return [linea.monto, lineaPorMonto(centimos(linea.monto), centimos(linea.precio))];
    case 'otro':
      return [linea.monto, null];
  }
}

function ventaMixta({ medio, lineas }: EntradaMixta): Record<string, unknown> {
  const cuentas = lineas.map(cuentaDeLinea);
  const importes = cuentas.map(([importe]) => importe);
  const { montoExacto, redondeo, total } = cuentaDe(
    importes.map((importe) => centimos(importe as number)),
    medio,
  );
  return {
    importes,
    gramos: cuentas.map(([, pesa]) => pesa),
    monto_exacto: montoExacto,
    redondeo,
    total,
  };
}

const reglas: Record<string, (entrada: Campos) => Campos> = {
  por_peso: (e) => ({
    importe: porPeso(gramos(campo(e, 'gramos')), centimos(campo(e, 'precio_kilo'))),
  }),
  por_monto: (e) => ({
    gramos: porMonto(centimos(campo(e, 'monto')), centimos(campo(e, 'precio_kilo'))),
  }),
  redondeo_efectivo: (e) => ({
    total: redondeoEfectivo(centimos(campo(e, 'monto_exacto'))),
  }),
  // Spec 005, CA-1 (regla 6).
  costo: (e) => ({
    costo: costoDe(campo(e, 'cantidad'), {
      pagado: campo(e, 'pagado'),
      cantidad: campo(e, 'llego'),
    }),
  }),
};

test('el archivo de vectores tiene el formato 1 y casos', () => {
  expect(formato).toBe(1);
  expect(casos.length).toBeGreaterThan(0);
});

// Spec 006, CA-1: 209. Spec 010, CA-1: y los 5 fiados, que no se redondean.
test('los casos de la regla `venta` son 214, y 5 son fiados', () => {
  const ventas = casos.filter((c) => c.regla === 'venta');
  expect(ventas).toHaveLength(214);
  const fiados = ventas.filter((c) => (c.entrada as EntradaVenta).medio === 'fiado');
  expect(fiados.map((c) => c.id)).toEqual([
    'venta-fiado-co-06',
    'venta-fiado-no-se-redondea',
    'venta-fiado-un-centimo',
    'venta-fiado-suma-antes',
    'venta-fiado-el-mayor',
  ]);
  // CO-06 (5 leches a 4.50) y 2.37, escritos a mano.
  expect(fiados.slice(0, 2).map((c) => c.esperado)).toEqual([
    { monto_exacto: 2250, redondeo: 0, total: 2250 },
    { monto_exacto: 237, redondeo: 0, total: 237 },
  ]);
});

// Spec 008, CA-1: los 1 031 de antes y los 224 nuevos. Spec 010, CA-1: y 5 más. Spec 011, CA-1: y
// los 24 pagos, al final.
test('son 1 284 casos: 212 de `venta_mixta`, y 7 sin resultado entre los que no son pagos', () => {
  expect(casos).toHaveLength(1284);
  expect(casos.slice(1255, 1260).map((c) => c.id.slice(0, 12))).toEqual(Array(5).fill('venta-fiado-'));
  expect(casos.filter((c) => c.regla === 'venta_mixta')).toHaveLength(212);
  const deAntes = casos.slice(0, 1260);
  expect(deAntes.filter((c) => c.esperado === null).map((c) => c.id)).toEqual([
    'por_peso-negativo',
    'por_peso-precio-negativo',
    'por_monto-monto-cero',
    'por_monto-precio-cero',
    'por_monto-los-dos-cero',
    'por_monto-negativo',
    'por_monto-precio-negativo',
  ]);
});

// Escritos a mano, de la tabla de «Pagar».
test('CA-1 · los de la regla `pago` son 24, al final, y 9 no se aceptan', () => {
  const pagos = casos.filter((c) => c.regla === 'pago');
  expect(pagos).toHaveLength(24);
  expect(pagos).toEqual(casos.slice(1260));
  expect(pagos.filter((c) => c.esperado === null).map((c) => c.id)).toEqual([
    'pago-efectivo-con-centimos',
    'pago-efectivo-de-mas',
    'pago-yape-de-mas',
    'pago-siete-centimos-efectivo',
    'pago-cero',
    'pago-negativo',
    'pago-sin-deuda',
    'pago-con-saldo-a-favor',
    'pago-nadie-paga-fiando',
  ]);
  const de = (id: string) => pagos.find((c) => c.id === id)?.esperado;
  expect(de('pago-co-06')).toEqual({ redondeo: 0, queda: 1250 });
  expect(de('pago-co-07')).toEqual({ redondeo: 0, queda: 700 });
  expect(de('pago-todo-con-redondeo')).toEqual({ redondeo: 7, queda: 0 });
  expect(de('pago-yape-no-redondea')).toEqual({ redondeo: 0, queda: 7 });
});

test.each(casos)('$id', ({ regla, entrada, esperado }) => {
  if ('lineas' in entrada) {
    if (regla === 'venta_mixta') {
      return expect(ventaMixta(entrada as EntradaMixta)).toEqual(esperado);
    }
    expect(regla).toBe('venta');
    return expect(venta(entrada as EntradaVenta)).toEqual(esperado);
  }
  if ('medio' in entrada) {
    expect(regla).toBe('pago');
    const { deuda, monto, medio } = entrada as EntradaPago;
    // El monto va como llega: uno que no sirve da `null`, y no puede lanzar.
    return expect(deudaConPagos().pagoDe(saldo(deuda), monto as Centimos, medio)).toEqual(esperado);
  }
  const calcular = reglas[regla];
  if (!calcular) throw new Error(`Regla desconocida: ${regla}`);
  if (esperado === null) return expect(() => calcular(entrada)).toThrow(RangeError);
  expect(calcular(entrada)).toEqual(esperado);
});
