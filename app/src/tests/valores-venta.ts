// Las tablas de spec 006 · contrato/valores.md, con lo que cambió la 008, copiadas fila por fila: las usan las pruebas del
// cálculo, de la venta y de las pantallas. No es una prueba. Todo escrito a mano, sin importar la
// app. Los montos van con el espacio común: la pantalla los muestra con uno que no corta. Lo que se
// vende por kilo o por monto está en `valores-kilo.ts`.

// ---------------------------------------------------------------- «Billetes»

/** Total y billetes, en céntimos. */
export const BILLETES: [total: number, billetes: number[]][] = [
  [30, [50, 100, 200]],
  [350, [500, 1000, 2000]],
  [1000, [2000, 5000, 10000]],
  [1700, [2000, 5000, 10000]],
  [2000, [5000, 10000, 20000]],
  [4500, [5000, 10000, 20000]],
  [6000, [10000, 20000]],
  [10000, [15000, 20000]],
  [12000, [15000, 20000]],
  [18000, [20000]],
  [20000, [25000, 30000]],
  [23000, [25000, 30000]],
];

/** Cómo se escribe un billete en su botón. */
export const BILLETE_ESCRITO: [centimos: number, texto: string][] = [
  [50, 'S/ 0.50'],
  [2000, 'S/ 20'],
];

/** «Otro»: lo que no sirve y lo que se dice. */
export const AVISO_DE_PAGO = {
  nada: 'Escribe con cuánto paga.',
  forma: 'Escribe el monto así: 10.50',
  alto: 'Lo más que puedes anotar es S/ 99999.99.',
};

// ---------------------------------------------------------------- «Avisos de la venta actual»

export const AVISO_DE_VENTA = {
  topeCantidad: 'Lo más que puedes vender de un producto es 9999.',
  // 008: ahora un producto puede ser varias líneas.
  topeLineas: 'Esta venta ya está llena. Cóbrala y empieza otra.',
  topeTotal: 'Una venta llega hasta S/ 999999.99. Cóbrala y empieza otra.',
  cantidadMal: 'Escribe un número entero, sin puntos ni comas. Así: 12',
  precioNuevo: 'Ahora cuesta S/ 5.00. Toca aquí para cambiarlo.',
  pasoAKilo: 'Ahora se vende por kilo. Quítalo y agrégalo otra vez para cobrar.',
  noPudoGuardar:
    'Tu celular no pudo guardar la venta. Toca «Confirmar venta» otra vez.',
  ilegible: 'Tu celular no pudo leer algunas ventas que faltaba enviar.',
  correccionEspera:
    'Una venta de este producto todavía se está guardando. Espera un momento y toca el botón otra vez.',
};

/** «Sin stock» (RF-025): el stock que se ve, lo que se lleva y el aviso, o `null`. */
export const AVISO_DE_STOCK: {
  stock: number;
  contado: boolean;
  lleva: number;
  aviso: string | null;
}[] = [
  { stock: 0, contado: false, lleva: 1, aviso: null },
  { stock: 3, contado: false, lleva: 9, aviso: null },
  { stock: -14, contado: false, lleva: 1, aviso: null },
  { stock: 24, contado: true, lleva: 3, aviso: null },
  { stock: 3, contado: true, lleva: 3, aviso: null },
  { stock: 2, contado: true, lleva: 3, aviso: 'La app dice que quedan 2. Puedes venderlo igual.' },
  { stock: 1, contado: true, lleva: 2, aviso: 'La app dice que queda 1. Puedes venderlo igual.' },
  { stock: 0, contado: true, lleva: 1, aviso: 'La app dice que no queda ninguno. Puedes venderlo igual.' },
  { stock: -2, contado: true, lleva: 1, aviso: 'Ya faltan registrar 2. Puedes venderlo igual.' },
  { stock: -1, contado: true, lleva: 1, aviso: 'Ya falta registrar 1. Puedes venderlo igual.' },
];

// ---------------------------------------------------------------- «Hora y saludo», en Lima

/** Un instante en UTC y la hora que se lee. */
export const HORAS: [instante: string, hora: string][] = [
  ['2026-12-22T15:42:00Z', '10:42 a. m.'],
  ['2026-12-22T17:00:00Z', '12:00 p. m.'],
  ['2026-12-22T05:00:00Z', '12:00 a. m.'],
];

export const SALUDOS: [instante: string, saludo: string][] = [
  ['2026-12-22T09:59:59Z', 'Buenas noches'],
  ['2026-12-22T10:00:00Z', 'Buenos días'],
  ['2026-12-22T16:59:59Z', 'Buenos días'],
  ['2026-12-22T17:00:00Z', 'Buenas tardes'],
  ['2026-12-22T23:59:59Z', 'Buenas tardes'],
  ['2026-12-23T00:00:00Z', 'Buenas noches'],
];

/** «Venta a medias de hace rato»: último cambio, ahora, y cómo se dice cuándo fue. */
export const DE_HACE_RATO: [cambio: string, ahora: string, dice: string][] = [
  ['2026-12-22T14:00:00Z', '2026-12-22T19:00:00Z', 'de hoy, 9:00 a. m.'],
  ['2026-12-21T23:40:00Z', '2026-12-22T15:42:00Z', 'de ayer, 6:40 p. m.'],
  ['2026-12-20T23:40:00Z', '2026-12-22T15:42:00Z', 'del 20 de diciembre, 6:40 p. m.'],
];
