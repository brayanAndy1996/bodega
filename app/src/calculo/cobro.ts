// Lo que se cobra, el vuelto y los billetes (spec 006, contrato/valores.md).
import type { Pago } from '@mi-bodega/cliente';

import { porMonto, porPeso, redondeoEfectivo } from './calculo';
import { centimos, entero, type Centimos, type Gramos } from './tipos';

export type Medio = Pago['medio'];

/** Lo más que suma una venta, y lo más con que se paga: S/ 999999.99. */
export const MONTO_MAXIMO = centimos(99_999_999);

/** Lo más que lleva una línea por peso o por monto: 999.999 kilos y S/ 99999.99. */
const GRAMOS_MAXIMOS = 999_999;
export const MONTO_DE_LINEA_MAXIMO = centimos(9_999_999);

const BILLETES = [50, 100, 200, 500, 1000, 2000, 5000, 10_000, 20_000];

/** El importe de una línea por unidad. */
export function porUnidad(cantidad: number, precio: Centimos): Centimos {
  return centimos(entero(cantidad, 'cantidad') * precio);
}

/** El importe de un peso. `cero`: no llega a un céntimo. */
export function lineaPorPeso(gramos: Gramos, precio: Centimos): Centimos | 'cero' | 'alto' {
  if (gramos > GRAMOS_MAXIMOS) return 'alto';
  return porPeso(gramos, precio) || 'cero';
}

/** Los gramos que salen de un monto. */
export function lineaPorMonto(monto: Centimos, precio: Centimos): Gramos | 'cero' | 'alto' {
  if (monto === 0) return 'cero';
  if (monto > MONTO_DE_LINEA_MAXIMO) return 'alto';
  const gramos = porMonto(monto, precio);
  return gramos > GRAMOS_MAXIMOS ? 'alto' : gramos;
}

/** Solo el efectivo se redondea, y una vez por venta. El total puede quedar en 0. */
export function cuentaDe(
  importes: Centimos[],
  medio: Medio,
): { montoExacto: Centimos; redondeo: Centimos; total: Centimos } {
  const montoExacto = centimos(importes.reduce((suma, importe) => suma + importe, 0));
  const total = medio === 'efectivo' ? redondeoEfectivo(montoExacto) : montoExacto;
  return { montoExacto, redondeo: centimos(montoExacto - total), total };
}

export function vuelto(
  total: Centimos,
  pagaCon: Centimos,
): { tipo: 'vuelto' | 'falta'; monto: Centimos } {
  return {
    tipo: pagaCon < total ? 'falta' : 'vuelto',
    monto: centimos(Math.abs(pagaCon - total)),
  };
}

/** Con qué es probable que paguen: hasta tres montos mayores que el total. */
export function billetesPara(total: Centimos): Centimos[] {
  const montos = BILLETES.filter((billete) => billete > total);
  if (montos.length < 3) {
    // El siguiente múltiplo de S/ 50 y el de S/ 100.
    montos.push(...[5000, 10_000].map((multiplo) => total - (total % multiplo) + multiplo));
  }
  return [...new Set(montos)]
    .filter((monto) => monto <= MONTO_MAXIMO)
    .sort((a, b) => a - b)
    .slice(0, 3)
    .map(centimos);
}
