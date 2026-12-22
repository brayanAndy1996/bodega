import type { Producto } from '@mi-bodega/cliente';

import { sinSeparadores } from './codigo';

/** En minúsculas y sin tildes: «Piña» y «pina» son lo mismo. */
export const sinTildes = (texto: string) =>
  texto.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

// Con miles de productos no se puede recalcular en cada tecla.
const nombres = new WeakMap<Producto, string>();

function nombreDe(producto: Producto): string {
  let nombre = nombres.get(producto);
  if (nombre === undefined) {
    nombre = sinTildes(producto.nombre);
    nombres.set(producto, nombre);
  }
  return nombre;
}

const comparar = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

/** Por todas las palabras del nombre o por 4 cifras seguidas del código. Ordena por nombre. */
export function buscar(productos: Producto[], texto: string): Producto[] {
  const palabras = sinTildes(texto).split(/\s+/).filter(Boolean);
  const escrito = sinSeparadores(texto);
  const cifras = /^[0-9]{4,}$/.test(escrito) ? escrito : null;
  return productos
    .filter((producto) => {
      const nombre = nombreDe(producto);
      return (
        palabras.every((palabra) => nombre.includes(palabra)) ||
        (cifras !== null && producto.codigo.includes(cifras))
      );
    })
    .sort((a, b) => comparar(nombreDe(a), nombreDe(b)) || comparar(a.codigo, b.codigo));
}
