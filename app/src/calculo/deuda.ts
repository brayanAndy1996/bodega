// La deuda de un cliente (spec 010, contrato/valores.md, «La deuda que se ve») y sus pagos (spec 011,
// «Pagar»).
import type { MedioDeCobro, MovimientoDeCuenta } from '@mi-bodega/cliente';

import { redondeoEfectivo } from './calculo';
import type { Medio } from './cobro';
import { centimos, type Centimos } from './tipos';

/** Céntimos enteros con signo: bajo cero es saldo a favor del cliente. */
export type Saldo = number & { readonly __marcaSaldo: true };

export function saldo(valor: number): Saldo {
  if (!Number.isSafeInteger(valor)) {
    throw new RangeError(`saldo: se esperaban céntimos enteros y llegó ${valor}`);
  }
  return valor as Saldo;
}

export const masFiados = (deuda: Saldo, fiados: Centimos[]): Saldo =>
  saldo(fiados.reduce<number>((suma, fiado) => suma + fiado, deuda));

/** 0 si no debe o tiene saldo a favor. */
export const loQueDebe = (deuda: Saldo): Centimos => centimos(Math.max(0, deuda));

/** Lo que hay que cobrar en total: un saldo a favor no resta. */
export const loQueTeDeben = (deudas: Saldo[]): Centimos =>
  centimos(deudas.reduce<number>((suma, deuda) => suma + loQueDebe(deuda), 0));

/** Lo que tiene a favor. 0 si debe. */
export const aFavor = (deuda: Saldo): Centimos => centimos(Math.max(0, 0 - deuda));

/** Lo que hay que entregar para no deber nada. 0: con ese medio no hay qué cobrar. */
export const paraQuedarEnCero = (deuda: Saldo, medio: MedioDeCobro): Centimos =>
  medio === 'efectivo' ? redondeoEfectivo(loQueDebe(deuda)) : loQueDebe(deuda);

/** Cómo quedaría con ese pago, o `null` si no se acepta. Solo se redondea al pagar todo en efectivo. */
export function pagoDe(
  deuda: Saldo,
  monto: Centimos,
  medio: Medio,
): { redondeo: Centimos; queda: Centimos } | null {
  if (medio === 'fiado' || monto <= 0 || monto > loQueDebe(deuda)) return null;
  // No hay monedas de menos de 10 céntimos.
  if (medio === 'efectivo' && monto % 10 !== 0) return null;
  const falta = centimos(deuda - monto);
  return monto === paraQuedarEnCero(deuda, medio)
    ? { redondeo: falta, queda: centimos(0) }
    : { redondeo: centimos(0), queda: falta };
}

/** Lo que se le devuelve si en efectivo entrega más de lo que se le puede cobrar. */
export const vueltoDePago = (deuda: Saldo, entrega: Centimos): Centimos =>
  centimos(Math.max(0, entrega - paraQuedarEnCero(deuda, 'efectivo')));

/** Lo que se llevó o lo que entregó, sin signo. */
export const montoDe = ({ cambio }: MovimientoDeCuenta): Centimos => centimos(Math.abs(cambio));

/** Lo que vuelve a la deuda al anular ese pago: lo que entregó más su redondeo. */
export const loQueVuelve = ({ cambio, redondeo }: MovimientoDeCuenta): Centimos =>
  centimos(redondeo - cambio);
