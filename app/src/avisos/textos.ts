// Lo que dicen «Avisos», la campana y la fecha de vencimiento (spec 017, contrato/valores.md).
import type { Producto } from '@mi-bodega/cliente';

import { escribirCantidad, textoDeStock } from '../calculo';
import { MESES } from '../ventas/textos';
import { diasParaVencer } from './avisos';

export const TITULO = 'Avisos';
export const SE_ESTAN_ACABANDO = 'Se están acabando';
export const VENCIMIENTOS = 'Vencimientos';
export const NADA_SE_ACABA = 'No se está acabando nada.';
export const NADA_VENCE = 'Nada vence en los próximos 15 días.';
export const PON_LA_FECHA =
  'Pon la fecha de vencimiento al registrar un producto y la app te avisa 15 días antes.';
export const ENVIAR_LISTA = 'Enviar lista de compras';
export const NECESITA_INTERNET = 'Necesita internet';

// ---------------------------------------------------------------- la campana, en «Inicio»

export const campanaDicha = (cuantos: number) =>
  cuantos ? `Avisos: ${cuantos} por revisar` : 'Avisos';

export const numeroDeCampana = (cuantos: number) => (cuantos > 99 ? '99+' : String(cuantos));

// ---------------------------------------------------------------- cada uno de las listas

type ConStock = Pick<Producto, 'stock' | 'contado' | 'se_vende_por'>;

/** «Stock: 2», «Stock: 2.5 kg», «Stock: −2». */
export const lineaDeStock = ({ stock, se_vende_por: forma }: ConStock) =>
  `Stock: ${stock < 0 ? '−' : ''}${escribirCantidad(Math.abs(stock), forma)}`;

/** «Agotado», «Quedan 2», «Faltan registrar 2». */
export const comoSeAcaba = (producto: ConStock) => textoDeStock(producto).texto;

export const queHacer = (vence: string, hoy: string) =>
  diasParaVencer(vence, hoy) < 0 ? 'Sácalo de la venta' : 'Ofrécelo primero';

/** «Venció ayer», «Vence hoy», «Vence mañana», «En 3 días». */
export function cuandoVence(vence: string, hoy: string): string {
  const dias = diasParaVencer(vence, hoy);
  if (dias === 0) return 'Vence hoy';
  if (dias === 1) return 'Vence mañana';
  if (dias === -1) return 'Venció ayer';
  return dias < 0 ? `Venció hace ${-dias} días` : `En ${dias} días`;
}

export const sinContarDicho = (cuantos: number) =>
  cuantos === 1
    ? '1 producto está sin contar. Cuéntalo y la app te avisará.'
    : `${cuantos} productos están sin contar. Cuéntalos y la app te avisará.`;

// ---------------------------------------------------------------- la fecha

export const CUANDO_VENCE = '¿Cuándo vence? (opcional)';
export const CUANDO_VENCE_LO_QUE_LLEGO = '¿Cuándo vence lo que llegó? (opcional)';
export const CASILLAS_DE_FECHA = { dia: 'Día', mes: 'Mes', anio: 'Año' };

/** «24 de diciembre de 2026», de «2026-12-24». */
export function fechaEnPalabras(fecha: string): string {
  const [anio, mes, dia] = fecha.split('-').map(Number);
  return `${dia} de ${MESES[mes! - 1]} de ${anio}`;
}

/** Lo entendido, debajo de las casillas. */
export function loEntendido(vence: string, hoy: string): string {
  const dias = diasParaVencer(vence, hoy);
  const fecha = fechaEnPalabras(vence);
  if (dias === 0) return `Vence hoy, ${fecha}.`;
  if (dias === 1) return `Vence el ${fecha}, mañana.`;
  if (dias === -1) return `Venció ayer, ${fecha}.`;
  return dias < 0
    ? `Venció el ${fecha}, hace ${-dias} días.`
    : `Vence el ${fecha}, en ${dias} días.`;
}

/** En «Llegó mercadería», antes de las casillas. `null`: no tenía fecha. */
export function alRecibir({
  vence,
  stock,
  contado,
}: Pick<Producto, 'vence' | 'stock' | 'contado'>): string | null {
  if (!vence) return null;
  const fecha = fechaEnPalabras(vence);
  return contado && stock <= 0
    ? `Lo que vencía el ${fecha} ya se acabó. Escribe la fecha de lo nuevo.`
    : `Lo que ya tienes vence el ${fecha}. Te avisará por lo que venza primero.`;
}

/** En «Detalle». `vencido` va en rojo. */
export function venceEnDetalle(vence: string, hoy: string) {
  const vencido = diasParaVencer(vence, hoy) < 0;
  return { texto: `${vencido ? 'Venció' : 'Vence'} el ${fechaEnPalabras(vence)}`, vencido };
}
