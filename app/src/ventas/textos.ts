// Lo que dicen las pantallas de vender (spec 006: plan.md, «Pantallas», y valores.md).
import type { Producto } from '@mi-bodega/cliente';

import {
  centimos,
  escribirCantidad,
  escribirSoles,
  MONTO_MAXIMO,
  uno,
  type Centimos,
} from '../calculo';
import type { Ventas } from './ventas';

/** Por qué no entró a la venta. */
export const AVISO_DE_TOPE = {
  tope_cantidad: 'Lo más que puedes vender de un producto es 9999.',
  tope_lineas: 'Esta venta ya está llena. Cóbrala y empieza otra.',
  tope_total: `Una venta llega hasta ${escribirSoles(MONTO_MAXIMO)}. Cóbrala y empieza otra.`,
  tope_peso: 'Con ese monto serían demasiados kilos. Revísalo.',
  en_cero: `Con ese peso saldría ${escribirSoles(centimos(0))}. Pesa un poco más, o véndelo por monto.`,
};

const AUN_NO = 'Todavía no se puede vender así desde la app.';
export const SE_VENDE_POR_KILO = `Se vende por kilo. ${AUN_NO}`;
export const porKilo = (nombre: string) => `${nombre} se vende por kilo. ${AUN_NO}`;

/** Bajo la línea de un producto que ahora se vende de la otra forma. */
export const cambioAForma = (forma: Producto['se_vende_por']) =>
  `Ahora se vende por ${forma}. Quítalo y agrégalo otra vez para cobrar.`;
/** Junto a «Cobrar»: el aviso de arriba puede no estar a la vista. */
export const quitaPorForma = ({ nombre, se_vende_por: forma }: Producto) =>
  `Para cobrar, quita ${nombre}: ahora se vende por ${forma}.`;

export const NADA_EN_LA_VENTA = 'Escanea o busca lo que se lleva tu cliente.';

export const cuantosProductos = (n: number) => `${n} ${n === 1 ? 'producto' : 'productos'}`;

// ---------------------------------------------------------------- lo que falta enviar (spec 007)

export const ILEGIBLE = 'Tu celular no pudo leer algunas ventas que faltaba enviar.';
export const TODAVIA_NO = 'Todavía no hay conexión. Prende los datos o acércate a un wifi.';

export const cuantasVentas = (n: number) => `${n} ${n === 1 ? 'venta' : 'ventas'}`;
export const faltanEnviar = (n: number) =>
  `${n === 1 ? 'Falta' : 'Faltan'} enviar ${cuantasVentas(n)}`;
export const noEntraron = (n: number, suma: Centimos) =>
  n === 1
    ? `1 venta de ${escribirSoles(suma)} no entró a tus cuentas`
    : `${n} ventas, ${escribirSoles(suma)}, no entraron a tus cuentas`;

/** El aviso de stock de todo lo que se lleva, o `null`. Con el stock que se ve (RF-025). */
export function avisoDeStock(
  { stock, contado, se_vende_por: forma }: Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>,
  lleva: number,
): string | null {
  if (!contado || lleva <= stock) return null;
  const falta = -stock;
  const dice =
    stock > 0
      ? `La app dice que ${stock === uno(forma) ? 'queda' : 'quedan'} ${escribirCantidad(stock, forma)}.`
      : stock === 0
        ? `La app dice que no queda ${forma === 'kilo' ? 'nada' : 'ninguno'}.`
        : `Ya ${falta === uno(forma) ? 'falta' : 'faltan'} registrar ${escribirCantidad(falta, forma)}.`;
  return `${dice} Puedes venderlo igual.`;
}

/** Un billete: «S/ 0.50», «S/ 20». */
export const escribirBillete = (monto: Centimos) => escribirSoles(monto).replace(/\.00$/, '');

/** El redondeo, que resta. */
export const escribirRedondeo = (monto: Centimos) => `−\u00a0${escribirSoles(monto)}`;

export const CERO_EN_EFECTIVO = `En efectivo quedaría en ${escribirSoles(centimos(0))}. Cobra con Yape o Plin, o agrega algo más.`;

// ---------------------------------------------------------------- la hora, en Lima (UTC − 5)

const DIA_MS = 24 * 60 * 60 * 1000;
const MESES = [
  'enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre',
  'octubre', 'noviembre', 'diciembre',
];

const enLima = (instante: number) => new Date(instante - 5 * 60 * 60 * 1000);
export const diaDeLima = (instante: number) =>
  Math.floor(enLima(instante).getTime() / DIA_MS);

/** «10:42 a. m.». */
export function escribirHora(instante: number): string {
  const fecha = enLima(instante);
  const h = fecha.getUTCHours();
  const minutos = String(fecha.getUTCMinutes()).padStart(2, '0');
  return `${h % 12 || 12}:${minutos}\u00a0${h < 12 ? 'a.\u00a0m.' : 'p.\u00a0m.'}`;
}

const diaYMes = (fecha: Date) => `${fecha.getUTCDate()} de ${MESES[fecha.getUTCMonth()]}`;

/** «hoy, 10:42 a. m.», «ayer, …», «mañana, …» o «20 de diciembre, …». */
export function escribirCuando(instante: number): string {
  const dias = diaDeLima(instante) - diaDeLima(Date.now());
  const dia =
    dias === 0
      ? 'hoy'
      : dias === -1
        ? 'ayer'
        : dias === 1
          ? 'mañana'
          : diaYMes(enLima(instante));
  return `${dia}, ${escribirHora(instante)}`;
}

/** «24 de diciembre de 2026, 4:15 p. m.». */
export function escribirFechaEntera(instante: number): string {
  const fecha = enLima(instante);
  return `${diaYMes(fecha)} de ${fecha.getUTCFullYear()}, ${escribirHora(instante)}`;
}

export function saludo(instante: number): string {
  const h = enLima(instante).getUTCHours();
  if (h >= 5 && h < 12) return 'Buenos días';
  return h >= 12 && h < 19 ? 'Buenas tardes' : 'Buenas noches';
}

/** La pregunta por una venta a medias de hace rato. */
export function preguntaPor({ desde, productos, total }: NonNullable<Ventas['olvidada']>): string {
  const hace = diaDeLima(Date.now()) - diaDeLima(desde);
  const fecha = enLima(desde);
  const dia =
    hace === 0
      ? 'de hoy'
      : hace === 1
        ? 'de ayer'
        : `del ${diaYMes(fecha)}`;
  return `Quedó una venta a medias ${dia}, ${escribirHora(desde)}: ${cuantosProductos(productos)}, ${escribirSoles(total)}.`;
}
