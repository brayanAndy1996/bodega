// Lo que se dice igual en más de una pantalla (contrato/valores.md de la 004 y la 005).
import type { Producto } from '@mi-bodega/cliente';

import { centimos, escribirCantidad, escribirSoles, textoDeStock, type Centimos } from '../calculo';

const soles = (monto: number) => escribirSoles(centimos(monto));

export const AVISO_DE_PRECIO = {
  vacio: 'Escribe el precio.',
  cero: `El precio debe ser de ${soles(1)} o más.`,
  alto: `El precio más alto es ${soles(9_999_999)}.`,
  forma: 'Escribe el precio así: 4.50',
};

/** Lo pagado y «Te costó». */
export const AVISO_DE_COSTO = {
  cero: 'Escribe cuánto pagaste, o déjalo vacío.',
  alto: `Lo más que puedes anotar es ${soles(9_999_999)}.`,
  forma: 'Escribe el monto así: 10.50',
};

/** Por qué no sirve la cantidad escrita: la que llegó o la que hay. */
export function avisoDeCantidad(
  falla: 'vacio' | 'forma' | 'cero' | 'alto',
  forma: Producto['se_vende_por'],
  para: 'llega' | 'hay',
): string {
  const kilo = forma === 'kilo';
  if (falla === 'forma') {
    return kilo
      ? 'Escribe los kilos con números. Medio kilo es 0.5'
      : 'Escribe un número entero, sin puntos ni comas. Así: 12';
  }
  if (falla === 'alto') {
    if (para === 'llega') {
      return `Lo más que puedes anotar de una vez es ${kilo ? '999.999 kilos' : '9999'}.`;
    }
    return `Lo más que puedes anotar es ${kilo ? '9999.999 kilos' : '99999'}.`;
  }
  return para === 'llega'
    ? 'Escribe cuánto llegó.'
    : 'Escribe cuánto hay. Si no queda nada, escribe 0.';
}

/** El peso y el precio del kilo no se parten; la línea se corta en el punto. */
export const sinCortar = (texto: string) =>
  texto
    .replace(/(\d) kg/g, '$1\u00a0kg')
    .replace(/ el kilo/g, '\u00a0el\u00a0kilo')
    .replace(/ · /g, '\u00a0· ');

/** El monto como va en una casilla, que ya tiene el «S/». */
export const enCasilla = (monto: number) => soles(monto).slice(3);

/** Lo que cuesta uno puede ser menos de un céntimo. */
export const escribirCosto = (costo: Centimos) =>
  costo === 0 ? `menos de ${soles(1)}` : escribirSoles(costo);

/** El stock en medio de una frase: «hay 46», «sin contar», «faltan registrar 2». */
export function resumenDeStock(
  producto: Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>,
): string {
  const { stock, contado, se_vende_por: forma } = producto;
  return stock < 0 || !contado
    ? textoDeStock(producto).texto.toLowerCase()
    : `hay ${escribirCantidad(stock, forma)}`;
}
