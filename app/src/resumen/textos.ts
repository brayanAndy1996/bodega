// Lo que dicen «Resumen» y la tarjeta de «Inicio» (spec 015; contrato/valores.md, «Textos en la app»).
// Los montos del servidor solo se muestran.
import type { MasVendido } from '@mi-bodega/cliente';

import { centimos, escribirCantidad, escribirSoles, sinSigno } from '../calculo';
import { cuantasVentas } from '../ventas/textos';

const soles = (monto: number) => escribirSoles(centimos(monto));

export const PERIODOS = [
  { cual: 'de_hoy', texto: 'Hoy', sinVentas: 'Hoy todavía no hay ventas.' },
  { cual: 'de_7_dias', texto: '7 días', sinVentas: 'En estos 7 días no hubo ventas.' },
  { cual: 'del_mes', texto: 'Este mes', sinVentas: 'Este mes todavía no hay ventas.' },
] as const;

export const BARRAS = 'Últimos 7 días';
export const PRODUCTOS = 'Lo que más vendiste';
export const CUADRAR = 'Para cuadrar tu caja';
export const PROBAR = 'Probar de nuevo';
export const SIN_INTERNET_CON_CIFRAS = 'Sin internet. Puede faltar lo último que se vendió.';
export const SIN_INTERNET_SIN_CIFRAS = 'Para ver tu resumen necesitas internet.';
export const GANANCIA_VACIA =
  'No se sabe cuánto ganaste: lo que vendiste no tiene costo anotado. Escribe cuánto te cuesta cada producto y lo sabrás en tus próximas ventas.';

export const HOY_VENDISTE = 'Hoy vendiste';
export const VER_RESUMEN = 'Ver resumen';
export const MAS_VENDIDO = 'Lo más vendido';
export const VER_TODOS = 'Ver todos';

/** El cuadro de la ganancia. `perdida` va en rojo. Vacía (`null` o sin venir): no se sabe. */
export function cuadroDeGanancia(ganancia: number | null | undefined) {
  if (ganancia == null) return { monto: '—', palabra: 'ganancia', perdida: false };
  const perdida = ganancia < 0;
  return {
    monto: escribirSoles(sinSigno(ganancia)),
    palabra: perdida ? 'pérdida' : 'ganancia',
    perdida,
  };
}

/** Bajo los cuadros, o `null`. Con la ganancia vacía y nada sin costo (sin ventas), nada. */
export function avisoDeCosto({
  ganancia,
  sin_costo,
}: {
  ganancia?: number | null;
  sin_costo: number;
}): string | null {
  if (sin_costo === 0) return null;
  return ganancia == null
    ? GANANCIA_VACIA
    : `${soles(sin_costo)} de lo que vendiste no tiene costo anotado. No está en tu ganancia.`;
}

export const deFiado = (monto: number) => `${soles(monto)} de lo que vendiste fue fiado.`;
export const dePagos = (monto: number) => `${soles(monto)} del efectivo son pagos de fiados.`;
export const deDevuelto = (monto: number) =>
  `Anulaste ${soles(monto)} en efectivo de ventas de antes. Si lo devolviste, réstalo de tu caja.`;

/** En «Resumen», con `n` de 1 en adelante. */
export const faltaEnviar = (n: number) =>
  n === 1
    ? 'Falta enviar 1 venta. No está en esta suma.'
    : `Faltan enviar ${cuantasVentas(n)}. No están en esta suma.`;

/** En «Inicio», debajo del monto. */
export const sinContar = (n: number) => `Sin contar ${n} por enviar`;

/** «5», «13.301 kg» o, si cambió de forma en el periodo, «3 y 1.5 kg». */
export function cuantoSeVendio({ unidades, gramos }: MasVendido): string {
  const kilos = gramos > 0 ? escribirCantidad(gramos, 'kilo') : '';
  if (!kilos) return String(unidades);
  return unidades > 0 ? `${unidades} y ${kilos}` : kilos;
}

const DIAS = ['domingo', 'lunes', 'martes', 'miércoles', 'jueves', 'viernes', 'sábado'];
/** `dia`, como lo escribe el servidor: «2026-12-22». */
const nombreDe = (dia: string) => DIAS[new Date(dia).getUTCDay()]!;

/** Bajo cada barra: «mié», …, y «hoy» en la última. */
export const bajoLaBarra = (dia: string, hoy: string) =>
  dia === hoy ? 'hoy' : nombreDe(dia).slice(0, 3);

/** Cómo oye el lector el dibujo de las barras. */
export const ventasPorDia = (dias: { dia: string; vendido: number }[], hoy: string) =>
  `Ventas por día: ${dias
    .map(({ dia, vendido }) => `${dia === hoy ? 'hoy' : nombreDe(dia)} ${soles(vendido)}`)
    .join(', ')}`;

/** Cómo oye el lector un producto de «Lo más vendido», con el precio del catálogo. */
export const agregarDicho = (nombre: string, precio: number, seVendePor: 'unidad' | 'kilo') =>
  `Agregar ${nombre}, ${soles(precio)}${seVendePor === 'kilo' ? ' el kilo' : ''}`;
