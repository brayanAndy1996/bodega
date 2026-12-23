// Las cuatro clases de línea de una venta (spec 008, contrato/valores.md, «Las cuatro líneas»).
// Todo lo que depende de cómo se vendió se decide aquí.
import type { DatosVenta, Producto } from '@mi-bodega/cliente';

import {
  escribirCantidad,
  escribirSoles,
  lineaPorMonto,
  lineaPorPeso,
  MONTO_DE_LINEA_MAXIMO,
  porMonto,
  porPeso,
  porUnidad,
  type Centimos,
  type Gramos,
} from '../calculo';

/** Lo que pidió el cliente de algo que va por kilo. */
export type Cuanto = { modo: 'peso'; gramos: Gramos } | { modo: 'monto'; monto: Centimos };

/** `clave` la distingue de las demás de su venta. El precio es el del kilo si va por kilo. */
type DeProducto = { clave: string; producto_id: string; nombre: string; precio: Centimos };

/** Lleva el dato que dio la persona: el importe y los gramos que salen de él no se guardan. */
export type Linea =
  /** Su `clave` es el producto: hay una sola. */
  | (DeProducto & { modo: 'unidad'; cantidad: number })
  | (DeProducto & Cuanto)
  /** «Otro monto»: sin producto. */
  | { clave: string; modo: 'otro'; monto: Centimos };

const CANTIDAD_MAXIMA = 9999;

export function importeDe(linea: Linea): Centimos {
  switch (linea.modo) {
    case 'unidad':
      return porUnidad(linea.cantidad, linea.precio);
    case 'peso':
      return porPeso(linea.gramos, linea.precio);
    case 'monto':
    case 'otro':
      return linea.monto;
  }
}

/** `null`: no pesa. */
export function gramosDe(linea: Linea): Gramos | null {
  switch (linea.modo) {
    case 'peso':
      return linea.gramos;
    case 'monto':
      return porMonto(linea.monto, linea.precio);
    case 'unidad':
    case 'otro':
      return null;
  }
}

/** Por qué esa línea no se puede vender, o `null`. */
export function fallaDe(
  linea: Linea,
): 'tope_cantidad' | 'tope_peso' | 'tope_total' | 'en_cero' | null {
  if (linea.modo === 'unidad') {
    return linea.cantidad > CANTIDAD_MAXIMA ? 'tope_cantidad' : null;
  }
  if (linea.modo === 'otro') {
    if (linea.monto === 0) return 'en_cero';
    return linea.monto > MONTO_DE_LINEA_MAXIMO ? 'tope_total' : null;
  }
  const sale =
    linea.modo === 'peso'
      ? lineaPorPeso(linea.gramos, linea.precio)
      : lineaPorMonto(linea.monto, linea.precio);
  if (sale === 'cero') return 'en_cero';
  return sale === 'alto' ? 'tope_peso' : null;
}

// ---------------------------------------------------------------- junto a su producto

type Vendido = Pick<Producto, 'id' | 'se_vende_por'>;

const formaDe = (linea: Linea) => (linea.modo === 'unidad' ? 'unidad' : 'kilo');

/** Es de ese producto, y de la forma en que se vende hoy. */
export const esDe = (linea: Linea, producto: Vendido): linea is Exclude<Linea, { modo: 'otro' }> =>
  linea.modo !== 'otro' &&
  linea.producto_id === producto.id &&
  formaDe(linea) === producto.se_vende_por;

/** Esa línea es de un producto que ahora se vende de la otra forma. */
export const cambioDeForma = (linea: Linea, producto: Producto | undefined): boolean =>
  producto !== undefined && !esDe(linea, producto);

/**
 * Lo que se lleva de cada producto, en unidades o en gramos. Lo vendido de la otra forma no
 * cuenta: no sale de su stock.
 */
export function loQueSeLleva(lineas: Linea[]): (producto: Vendido) => number {
  const suma = new Map<string, number>();
  for (const linea of lineas) {
    if (linea.modo === 'otro') continue;
    const cual = `${formaDe(linea)} ${linea.producto_id}`;
    const cuanto = linea.modo === 'unidad' ? linea.cantidad : (gramosDe(linea) ?? 0);
    suma.set(cual, (suma.get(cual) ?? 0) + cuanto);
  }
  return ({ id, se_vende_por: forma }) => suma.get(`${forma} ${id}`) ?? 0;
}

/** El número de la esquina en cada producto: las unidades, o cuántas pesadas. */
export function cuantosVan(lineas: Linea[]): Map<string, number> {
  const van = new Map<string, number>();
  for (const linea of lineas) {
    if (linea.modo === 'otro') continue;
    const id = linea.producto_id;
    van.set(id, (van.get(id) ?? 0) + (linea.modo === 'unidad' ? linea.cantidad : 1));
  }
  return van;
}

// ---------------------------------------------------------------- cómo se lee

export const nombreDe = (linea: Linea): string =>
  linea.modo === 'otro' ? 'Otro monto' : linea.nombre;

/** «0.571 kg». */
const pesoDe = (linea: Linea) => escribirCantidad(gramosDe(linea) ?? 0, 'kilo');

/** «3 × S/ 4.50», «0.571 kg · S/ 3.50 el kilo» o «Sin producto». */
export function detalleDe(linea: Linea): string {
  if (linea.modo === 'otro') return 'Sin producto';
  const precio = escribirSoles(linea.precio);
  return linea.modo === 'unidad'
    ? `${linea.cantidad} × ${precio}`
    : `${pesoDe(linea)} · ${precio} el kilo`;
}

/** En una sola frase: «3 × Leche Gloria», «0.571 kg · Papa amarilla» u «Otro monto». */
export function resumenDe(linea: Linea): string {
  if (linea.modo === 'otro') return nombreDe(linea);
  return linea.modo === 'unidad'
    ? `${linea.cantidad} × ${linea.nombre}`
    : `${pesoDe(linea)} · ${linea.nombre}`;
}

// ---------------------------------------------------------------- cómo viaja y cómo se guarda

/** Solo lo que pasó: ni la `clave` ni lo que se calcula. Un campo de más y no la aceptan. */
export function paraEnviarla(linea: Linea): DatosVenta['lineas'][number] {
  if (linea.modo === 'otro') return { modo: linea.modo, monto: linea.monto };
  const { modo, producto_id, precio } = linea;
  switch (modo) {
    case 'unidad':
      return { modo, producto_id, cantidad: linea.cantidad, precio };
    case 'peso':
      return { modo, producto_id, gramos: linea.gramos, precio };
    case 'monto':
      return { modo, producto_id, monto: linea.monto, precio };
  }
}

const positivo = (valor: unknown) => Number.isSafeInteger(valor) && Number(valor) > 0;

/** Una línea del archivo, o `null` si no se entiende. */
export function entenderLinea(guardada: unknown): Linea | null {
  if (typeof guardada !== 'object' || guardada === null) return null;
  const linea: Partial<Record<string, unknown>> = { ...guardada };
  if (linea.modo === undefined) {
    // La dejó la app de la 006 o la 007: es por unidad.
    linea.modo = 'unidad';
    linea.clave = linea.producto_id;
  }
  const { modo, cantidad, gramos, monto } = linea;
  const cuanto = { unidad: cantidad, peso: gramos, monto, otro: monto }[String(modo)];
  const bien =
    typeof linea.clave === 'string' &&
    positivo(cuanto) &&
    (modo === 'otro' ||
      (typeof linea.producto_id === 'string' &&
        typeof linea.nombre === 'string' &&
        positivo(linea.precio)));
  return bien ? (linea as Linea) : null;
}
