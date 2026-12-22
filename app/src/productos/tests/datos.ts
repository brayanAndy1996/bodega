// Productos inventados para las pruebas (spec 004). No es una prueba y no importa nada de la app:
// los dígitos de control se calculan aquí, aparte de la función que se prueba.
import type { Producto } from '@mi-bodega/cliente';

/** Agrega el dígito de control a 12 cifras (o 7), como dice valores.md, «Código». */
export function conControl(cifras: string): string {
  const suma = [...cifras]
    .reverse()
    .reduce((total, cifra, i) => total + Number(cifra) * (i % 2 === 0 ? 3 : 1), 0);
  return cifras + String((10 - (suma % 10)) % 10);
}

export const idDeProducto = (n: number) =>
  `00000000-0000-4000-9000-${String(n).padStart(12, '0')}`;

/** El producto inventado número `n`: con su código de fábrica y `version` = `n`. */
export function unProducto(n: number, cambios: Partial<Producto> = {}): Producto {
  return {
    id: idDeProducto(n),
    codigo: conControl(`775${String(n).padStart(9, '0')}`),
    nombre: `Producto inventado ${String(n).padStart(4, '0')}`,
    se_vende_por: 'unidad',
    precio: 100 + n,
    // Como queda un producto que viene de la 004: sin contar.
    stock: 0,
    contado: false,
    version: n,
    edicion: 1,
    ...cambios,
  };
}

/** Del 1 al `cuantos`. */
export const productos = (cuantos: number): Producto[] =>
  Array.from({ length: cuantos }, (_, i) => unProducto(i + 1));

// Los cuatro de la tabla de valores.md, «Buscar».
export const GLORIA = unProducto(1, { nombre: 'Leche Gloria 400 g', codigo: '7751271021975', precio: 450 });
export const PINA = unProducto(2, { nombre: 'Piña en almíbar', codigo: '0036000291452' });
export const FRANCES = unProducto(3, { nombre: 'Pan francés', codigo: '2413860000017' });
export const CAFE = unProducto(4, { nombre: 'Café molido 200 g', codigo: '96385074' });
export const DE_LA_TABLA = [GLORIA, PINA, FRANCES, CAFE];
