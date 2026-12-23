// Cantidades: unidades, o gramos si el producto es por kilo; siempre enteros.
import type { Producto } from '@mi-bodega/cliente';

import { gramos, type Gramos } from './tipos';

type Forma = Producto['se_vende_por'];

/** Lo más que se anota de una vez, y lo más que puede haber al contar. */
const TOPES = {
  llega: { unidad: 9999, kilo: 999999 },
  hay: { unidad: 99999, kilo: 9999999 },
};

/** 1 unidad, o 1 000 gramos si es por kilo. */
export function uno(forma: Forma): number {
  return forma === 'kilo' ? 1000 : 1;
}

/** La cantidad que escribe la persona, o por qué no sirve. Se arma juntando cifras. */
export function leerCantidad(
  texto: string,
  forma: Forma,
  para: keyof typeof TOPES,
): number | 'vacio' | 'forma' | 'cero' | 'alto' {
  const escrito = texto.trim();
  if (!escrito) return 'vacio';
  const patron = forma === 'kilo' ? /^([0-9]+)(?:[.,]([0-9]{0,3}))?$/ : /^([0-9]+)$/;
  const partes = patron.exec(escrito);
  if (!partes) return 'forma';
  const [, enteros = '', decimales = ''] = partes;
  const cantidad = Number(forma === 'kilo' ? enteros + decimales.padEnd(3, '0') : enteros);
  if (cantidad === 0 && para === 'llega') return 'cero';
  return cantidad > TOPES[para][forma] ? 'alto' : cantidad;
}

/** Por peso. Sin punto, de 10 a 999 no se sabe si son gramos o kilos: vuelven los dos. */
export function leerPeso(
  texto: string,
): Gramos | { gramos: Gramos; kilos: Gramos } | 'vacio' | 'forma' | 'cero' | 'alto' {
  const escrito = texto.trim();
  const sinPunto = /^[0-9]+$/.test(escrito) ? Number(escrito) : 0;
  if (sinPunto >= 1000) return sinPunto > TOPES.llega.kilo ? 'alto' : gramos(sinPunto);
  const kilos = leerCantidad(escrito, 'kilo', 'llega');
  if (typeof kilos !== 'number') return kilos;
  return sinPunto >= 10
    ? { gramos: gramos(sinPunto), kilos: gramos(kilos) }
    : gramos(kilos);
}

/** Las dos filas de «Por peso», en gramos. Se elige uno de cada una y se suman. */
export const ATAJOS_DE_PESO: readonly (readonly Gramos[])[] = [
  [100, 250, 500, 750].map(gramos),
  [1000, 2000, 3000, 5000].map(gramos),
];

/** Los atajos que forman ese peso, uno de cada fila a lo más. Si no sale de ellos, ninguno. */
export function atajosDe(peso: Gramos): Gramos[] {
  const chico = peso % 1000;
  const partes = [chico, peso - chico].filter((parte) => parte > 0).map(gramos);
  return partes.every((parte) => ATAJOS_DE_PESO.flat().includes(parte)) ? partes : [];
}

/** El peso tras tocar un atajo: se quita si estaba, y si no reemplaza al de su fila. */
export function conAtajo(habia: Gramos, atajo: Gramos): Gramos {
  const puestos = atajosDe(habia);
  const deLaOtraFila = puestos.find((puesto) => puesto < 1000 !== atajo < 1000) ?? 0;
  return gramos(deLaOtraFila + (puestos.includes(atajo) ? 0 : atajo));
}

/** Como va en casillas y botones: «46», «2.5 kg». */
export function escribirCantidad(cantidad: number, forma: Forma): string {
  if (forma === 'unidad') return String(cantidad);
  const gramos = cantidad % 1000;
  const decimales = String(gramos).padStart(3, '0').replace(/0+$/, '');
  return `${(cantidad - gramos) / 1000}${decimales && `.${decimales}`} kg`;
}

/** «2 kilos y 500 gramos». Con 0, nada. */
export function enPalabras(gramos: number): string {
  const resto = gramos % 1000;
  const kilos = (gramos - resto) / 1000;
  return [
    kilos && `${kilos} ${kilos === 1 ? 'kilo' : 'kilos'}`,
    resto && `${resto} ${resto === 1 ? 'gramo' : 'gramos'}`,
  ]
    .filter(Boolean)
    .join(' y ');
}

/** El stock como se dice en la lista. Sin contar no se avisa nada, tampoco bajo cero. */
export function textoDeStock({
  stock,
  contado,
  se_vende_por: forma,
}: Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>): {
  texto: string;
  tono: 'normal' | 'alerta' | 'gris';
} {
  if (!contado) return { texto: 'Sin contar', tono: 'gris' };
  if (stock < 0) {
    const falta = -stock;
    const verbo = falta === uno(forma) ? 'Falta' : 'Faltan';
    return { texto: `${verbo} registrar ${escribirCantidad(falta, forma)}`, tono: 'alerta' };
  }
  if (stock === 0) return { texto: 'Agotado', tono: 'alerta' };
  const verbo = stock === uno(forma) ? 'Queda' : 'Quedan';
  return { texto: `${verbo} ${escribirCantidad(stock, forma)}`, tono: 'normal' };
}
