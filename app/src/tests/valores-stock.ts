// Las tablas de spec 005 · contrato/valores.md, copiadas fila por fila: las usan las pruebas del
// cálculo y las de las pantallas. No es una prueba. Todo escrito a mano, sin importar la app.
import type { Producto } from '@mi-bodega/cliente';

type Forma = Producto['se_vende_por'];

// ---------------------------------------------------------------- «Costo»

export type FilaDeCosto = {
  forma: Forma;
  /** Lo pagado, en céntimos, y lo que llegó, en unidades o gramos. */
  pagado: number;
  llego: number;
  precio: number;
  /** El costo de 1 unidad o 1 000 g, ya redondeado. */
  teCuesta: number;
  tipo: 'gana' | 'pierde' | 'igual';
  monto: number;
  /** Como se ve en pantalla. */
  enPantalla: { teCuesta: string; ganas: string };
};

export const COSTOS: FilaDeCosto[] = [
  {
    forma: 'unidad', pagado: 1000, llego: 50, precio: 30,
    teCuesta: 20, tipo: 'gana', monto: 10,
    enPantalla: { teCuesta: 'S/ 0.20', ganas: 'S/ 0.10' },
  },
  {
    forma: 'unidad', pagado: 1000, llego: 3, precio: 350,
    teCuesta: 333, tipo: 'gana', monto: 17,
    enPantalla: { teCuesta: 'S/ 3.33', ganas: 'S/ 0.17' },
  },
  {
    forma: 'unidad', pagado: 1000, llego: 12, precio: 100,
    teCuesta: 83, tipo: 'gana', monto: 17,
    enPantalla: { teCuesta: 'S/ 0.83', ganas: 'S/ 0.17' },
  },
  {
    forma: 'kilo', pagado: 4500, llego: 20000, precio: 350,
    teCuesta: 225, tipo: 'gana', monto: 125,
    enPantalla: { teCuesta: 'S/ 2.25', ganas: 'S/ 1.25' },
  },
  {
    forma: 'unidad', pagado: 1750, llego: 50, precio: 30,
    teCuesta: 35, tipo: 'pierde', monto: 5,
    enPantalla: { teCuesta: 'S/ 0.35', ganas: 'S/ 0.05' },
  },
  {
    forma: 'unidad', pagado: 1500, llego: 50, precio: 30,
    teCuesta: 30, tipo: 'igual', monto: 0,
    enPantalla: { teCuesta: 'S/ 0.30', ganas: 'S/ 0.00' },
  },
  {
    forma: 'unidad', pagado: 30, llego: 100, precio: 10,
    teCuesta: 0, tipo: 'gana', monto: 10,
    enPantalla: { teCuesta: 'menos de S/ 0.01', ganas: 'S/ 0.10' },
  },
];

// ---------------------------------------------------------------- «Cantidad escrita»

/** `llega`: lo que entra; `hay`: lo que se cuenta. */
export type Para = 'llega' | 'hay';

/** Lo que se escribe y en cuánto queda (unidades o gramos). Vale para `llega` y para `hay`. */
export const CANTIDADES: [Forma, string, number][] = [
  ['unidad', '50', 50],
  ['unidad', ' 0050 ', 50],
  ['kilo', '2.5', 2500],
  ['kilo', '2,500', 2500],
  ['kilo', '2.500', 2500],
  ['kilo', '0.150', 150],
  ['kilo', '0,05', 50],
  ['kilo', '0.001', 1],
  ['kilo', '1', 1000],
  ['kilo', '1.', 1000],
  ['kilo', '999.999', 999999],
];

export const MAL_UNIDAD = ['2.5', '1,000', '1.000', '-3', '3e2', '12 34', '５０'];
export const MAL_KILO = ['.5', 'medio', '1/2', '2.5005', '1.234,5', '2.5 kg'];

export const AVISO_DE_CANTIDAD = {
  formaUnidad: 'Escribe un número entero, sin puntos ni comas. Así: 12',
  formaKilo: 'Escribe los kilos con números. Medio kilo es 0.5',
  llegaNada: 'Escribe cuánto llegó.',
  llegaAltoUnidad: 'Lo más que puedes anotar de una vez es 9999.',
  llegaAltoKilo: 'Lo más que puedes anotar de una vez es 999.999 kilos.',
  hayVacio: 'Escribe cuánto hay. Si no queda nada, escribe 0.',
  hayAltoUnidad: 'Lo más que puedes anotar es 99999.',
  hayAltoKilo: 'Lo más que puedes anotar es 9999.999 kilos.',
};

// ---------------------------------------------------------------- «Cómo se dice»

/** Cantidad, forma, en casillas y botones, y en palabras (solo por kilo). */
export const ESCRITAS: [number, Forma, string, string | null][] = [
  [46, 'unidad', '46', null],
  [2500, 'kilo', '2.5 kg', '2 kilos y 500 gramos'],
  [150, 'kilo', '0.15 kg', '150 gramos'],
  [20050, 'kilo', '20.05 kg', '20 kilos y 50 gramos'],
  [1000, 'kilo', '1 kg', '1 kilo'],
  [1001, 'kilo', '1.001 kg', '1 kilo y 1 gramo'],
  [1, 'kilo', '0.001 kg', '1 gramo'],
];

export type FilaDeStock = {
  stock: number;
  contado: boolean;
  forma: Forma;
  lista: string;
  tono: 'normal' | 'alerta' | 'gris';
  /** Lo que sigue al precio en la tarjeta del escáner, tras « · ». */
  escaner: string;
};

/** Sin contar es «Sin contar» también bajo cero: lo cambió la 006 («Cambia de la 005»). */
export const STOCKS: FilaDeStock[] = [
  { stock: 46, contado: true, forma: 'unidad', lista: 'Quedan 46', tono: 'normal', escaner: 'quedan 46' },
  { stock: 1, contado: true, forma: 'unidad', lista: 'Queda 1', tono: 'normal', escaner: 'queda 1' },
  { stock: 2500, contado: true, forma: 'kilo', lista: 'Quedan 2.5 kg', tono: 'normal', escaner: 'quedan 2.5 kg' },
  { stock: 1000, contado: true, forma: 'kilo', lista: 'Queda 1 kg', tono: 'normal', escaner: 'queda 1 kg' },
  { stock: 0, contado: true, forma: 'unidad', lista: 'Agotado', tono: 'alerta', escaner: 'agotado' },
  { stock: 0, contado: true, forma: 'kilo', lista: 'Agotado', tono: 'alerta', escaner: 'agotado' },
  { stock: 0, contado: false, forma: 'unidad', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: 0, contado: false, forma: 'kilo', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  // Si se anula una venta vieja, uno sin contar puede quedar sobre 0.
  { stock: 3, contado: false, forma: 'unidad', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: 500, contado: false, forma: 'kilo', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: -2, contado: true, forma: 'unidad', lista: 'Faltan registrar 2', tono: 'alerta', escaner: 'faltan registrar 2' },
  { stock: -2, contado: false, forma: 'unidad', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: -14, contado: false, forma: 'unidad', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: -1, contado: true, forma: 'unidad', lista: 'Falta registrar 1', tono: 'alerta', escaner: 'falta registrar 1' },
  { stock: -1, contado: false, forma: 'unidad', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  { stock: -500, contado: true, forma: 'kilo', lista: 'Faltan registrar 0.5 kg', tono: 'alerta', escaner: 'faltan registrar 0.5 kg' },
  { stock: -500, contado: false, forma: 'kilo', lista: 'Sin contar', tono: 'gris', escaner: 'sin contar' },
  // No está en la tabla: como «Queda 1 kg», en singular.
  { stock: -1000, contado: true, forma: 'kilo', lista: 'Falta registrar 1 kg', tono: 'alerta', escaner: 'falta registrar 1 kg' },
];
