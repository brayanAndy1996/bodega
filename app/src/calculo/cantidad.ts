// Cantidades: unidades, o gramos si el producto es por kilo; siempre enteros.
import type { Producto } from '@mi-bodega/cliente';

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
