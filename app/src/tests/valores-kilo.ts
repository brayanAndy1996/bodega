// Las tablas de spec 008 · contrato/valores.md, copiadas fila por fila: las usan las pruebas del
// cálculo, de la venta y de las pantallas. No es una prueba. Todo escrito a mano, sin importar la
// app. Dinero en céntimos y peso en gramos. En los textos los montos van con el espacio común: la
// pantalla los muestra con uno que no corta.

/** Los precios del kilo de las tablas: papa, queso y azafrán. */
export const KILO = { papa: 350, queso: 2200, azafran: 900_000 };

// ---------------------------------------------------------------- «Topes»

export const TOPE_DE_GRAMOS = 999_999;
export const TOPE_DE_MONTO = 9_999_999;

// ---------------------------------------------------------------- «Tablas de cálculo»

/** Papa por peso. Con 1 g saldría S/ 0.00: no se vende. */
export const PESOS: [gramos: number, importe: number | 'cero', escrito: string][] = [
  [100, 35, 'S/ 0.35'],
  [250, 88, 'S/ 0.88'],
  [500, 175, 'S/ 1.75'],
  [750, 263, 'S/ 2.63'],
  [1000, 350, 'S/ 3.50'],
  [1250, 438, 'S/ 4.38'],
  [2500, 875, 'S/ 8.75'],
  [677, 237, 'S/ 2.37'],
  [2, 1, 'S/ 0.01'],
  [1, 'cero', 'S/ 0.00'],
];

/** Por monto: papa, y al final el azafrán. `pesa` es lo que se lee bajo la cifra. */
export const MONTOS: [monto: number, precio: number, gramos: number, pesa: string][] = [
  [50, KILO.papa, 143, 'Pesa 0.143 kg'],
  [100, KILO.papa, 286, 'Pesa 0.286 kg'],
  [150, KILO.papa, 429, 'Pesa 0.429 kg'],
  [200, KILO.papa, 571, 'Pesa 0.571 kg'],
  [300, KILO.papa, 857, 'Pesa 0.857 kg'],
  [500, KILO.papa, 1429, 'Pesa 1.429 kg'],
  [1000, KILO.papa, 2857, 'Pesa 2.857 kg'],
  [10, KILO.azafran, 1, 'Pesa 0.001 kg'],
];

// ---------------------------------------------------------------- «Por peso: atajos»

/** Las dos filas: lo que dice cada uno y sus gramos. */
export const ATAJOS_CHICOS: [texto: string, gramos: number][] = [
  ['100 g', 100],
  ['¼ kilo', 250],
  ['½ kilo', 500],
  ['¾ kilo', 750],
];
export const ATAJOS_GRANDES: [texto: string, gramos: number][] = [
  ['1 kilo', 1000],
  ['2 kilos', 2000],
  ['3 kilos', 3000],
  ['5 kilos', 5000],
];

/** Lo que había, el atajo que se toca y lo que queda. 0 es nada. */
export const TOQUES_DE_ATAJO: [habia: number, atajo: number, queda: number][] = [
  [0, 500, 500],
  [250, 1000, 1250],
  [1250, 500, 1500],
  [1500, 1000, 500],
  [500, 500, 0],
  [677, 1000, 1000],
  [4000, 250, 250],
];

/** «Por monto» y «Otro monto»: los cinco atajos (plan.md, «Pantallas»). */
export const ATAJOS_DE_MONTO: [texto: string, monto: number][] = [
  ['S/ 1', 100],
  ['S/ 2', 200],
  ['S/ 3', 300],
  ['S/ 5', 500],
  ['S/ 10', 1000],
];

// ---------------------------------------------------------------- «Por peso: lo escrito»

/** Lo que se entiende sin preguntar. */
export const ESCRITO_POR_PESO: [texto: string, gramos: number][] = [
  ['0.677', 677],
  ['0,677', 677],
  ['1.25', 1250],
  ['1,250', 1250],
  ['2', 2000],
  ['9', 9000],
  ['1000', 1000],
  ['1250', 1250],
  ['999999', 999999],
  ['10.', 10000],
];

/** Lo que se pregunta: tantos gramos, o tantos kilos (aquí, también en gramos). */
export const DUDOSO: [texto: string, gramos: number, kilos: number][] = [
  ['10', 10, 10_000],
  ['677', 677, 677_000],
  ['999', 999, 999_000],
];

/** La pregunta de «677» con la papa y sus dos botones. */
export const PREGUNTA_677 = {
  pregunta: '¿677 gramos o 677 kilos?',
  gramos: '677 gramos · S/ 2.37',
  kilos: '677 kilos · S/ 2369.50',
};

// ---------------------------------------------------------------- «Avisos»

/** Los que salen sobre el botón de las dos hojas. */
export const AVISO_DE_HOJA = {
  montoNada: 'Escribe cuántos soles quiere.',
  otroNada: 'Escribe cuánto vas a cobrar.',
  montoForma: 'Escribe el monto así: 2.50',
  montoAlto: 'Lo más que puedes anotar es S/ 99999.99.',
  muchosKilos: 'Con ese monto serían demasiados kilos. Revísalo.',
  pesoNada: 'Escribe cuánto pesa.',
  pesoForma: 'Escribe los kilos con números. Medio kilo es 0.5',
  pesoAlto: 'Lo más que puedes vender de una vez es 999.999 kilos.',
  faltaElegir: 'Toca si son gramos o kilos.',
  enCero: 'Con ese peso saldría S/ 0.00. Pesa un poco más, o véndelo por monto.',
  topeLineas: 'Esta venta ya está llena. Cóbrala y empieza otra.',
  topeTotal: 'Una venta llega hasta S/ 999999.99. Cóbrala y empieza otra.',
  pasoAUnidad: 'Ahora se vende por unidad. Cierra y agrégalo otra vez.',
};

/** Bajo su línea, en «Venta actual». */
export const AVISO_DE_LINEA = {
  precioNuevo: 'Ahora cuesta S/ 4.00 el kilo. Toca aquí para cambiarlo.',
  pasoAKilo: 'Ahora se vende por kilo. Quítalo y agrégalo otra vez para cobrar.',
  pasoAUnidad: 'Ahora se vende por unidad. Quítalo y agrégalo otra vez para cobrar.',
};

/** «Sin stock»: el que se ve, los gramos de cada línea de ese producto y el aviso, o `null`. */
export const AVISO_DE_STOCK_POR_KILO: {
  stock: number;
  contado: boolean;
  lleva: number[];
  aviso: string | null;
}[] = [
  { stock: 2500, contado: true, lleva: [1250, 1250], aviso: null },
  { stock: 2500, contado: true, lleva: [3000], aviso: 'La app dice que quedan 2.5 kg. Puedes venderlo igual.' },
  { stock: 2500, contado: true, lleva: [1250, 1251], aviso: 'La app dice que quedan 2.5 kg. Puedes venderlo igual.' },
  { stock: 1000, contado: true, lleva: [1250], aviso: 'La app dice que queda 1 kg. Puedes venderlo igual.' },
  { stock: 0, contado: true, lleva: [1], aviso: 'La app dice que no queda nada. Puedes venderlo igual.' },
  { stock: -500, contado: true, lleva: [100], aviso: 'Ya faltan registrar 0.5 kg. Puedes venderlo igual.' },
  { stock: -1000, contado: true, lleva: [100], aviso: 'Ya falta registrar 1 kg. Puedes venderlo igual.' },
  { stock: 0, contado: false, lleva: [3000], aviso: null },
  { stock: 100, contado: false, lleva: [3000], aviso: null },
  { stock: -500, contado: false, lleva: [1250, 1250], aviso: null },
];
