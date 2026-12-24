// La deuda de un cliente (spec 010, contrato/valores.md, «La deuda que se ve»).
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
