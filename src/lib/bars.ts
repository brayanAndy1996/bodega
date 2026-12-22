import JsBarcode from 'jsbarcode';
import { symbologyFor } from './codes';

/** Barras de un código como texto de unos (barra) y ceros (espacio). */
export function encodeBars(code: string): string {
  const target: { encodings?: { data: string }[] } = {};
  JsBarcode(target, code, { format: symbologyFor(code), flat: true } as JsBarcode.Options);
  return (target.encodings ?? []).map((e) => e.data).join('');
}

/** Agrupa las barras contiguas: [posición, ancho] en módulos. */
export function barRuns(bits: string): [number, number][] {
  return [...bits.matchAll(/1+/g)].map((m) => [m.index, m[0].length]);
}
