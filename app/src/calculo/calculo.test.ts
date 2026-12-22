import { readFileSync } from 'node:fs';
import path from 'node:path';

import {
  centimos,
  costoDe,
  cuentaDe,
  gramos,
  porMonto,
  porPeso,
  porUnidad,
  redondeoEfectivo,
  type Medio,
} from '.';

type Campos = Record<string, number>;
/** La regla `venta` es la única que no lleva solo números. */
type EntradaVenta = { medio: Medio; lineas: [cantidad: number, precio: number][] };
type Caso = { id: string; regla: string; entrada: Campos | EntradaVenta; esperado: Campos };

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

// Spec 006, CA-1.
test('los casos de la regla `venta` son 209', () => {
  expect(casos.filter((c) => c.regla === 'venta')).toHaveLength(209);
});

test.each(casos)('$id', ({ regla, entrada, esperado }) => {
  if ('lineas' in entrada) {
    expect(regla).toBe('venta');
    return expect(venta(entrada as EntradaVenta)).toEqual(esperado);
  }
  const calcular = reglas[regla];
  if (!calcular) throw new Error(`Regla desconocida: ${regla}`);
  expect(calcular(entrada)).toEqual(esperado);
});
