// Lo que dicen los gastos y las compras (spec 016; contrato/valores.md, «Textos en la app»), y los días
// y meses que se nombran. Los montos del servidor solo se muestran.
import type { Compra, CompraAnulada, Gasto } from '@mi-bodega/cliente';

import { centimos, escribirCantidad, escribirSoles, textoDeStock } from '../calculo';
import { diaDeLima, MESES, nombreDelDia } from '../ventas/textos';

export const soles = (monto: number) => escribirSoles(centimos(monto));

export const LADOS = [
  { cual: 'gastos', texto: 'Gastos' },
  { cual: 'compras', texto: 'Compras' },
] as const;
export type Lado = (typeof LADOS)[number]['cual'];

export const TITULO = 'Gastos y compras';
export const TARJETA = 'Gastos';
export const NO_RESTADOS = 'No están restados de tu ganancia ni de tu efectivo.';
export const VER_GASTOS = 'Ver gastos';
export const SIN_GASTOS = 'No anotaste gastos.';
export const ANOTAR_UNO = 'Anotar un gasto';

export const ANOTAR = 'Anotar gasto';
export const NECESITA_INTERNET = 'Necesita internet';
export const PROBAR = 'Probar de nuevo';
export const PUEDE_FALTAR = 'Sin internet. Puede faltar lo último que anotaste.';
export const PARA_VER: Record<Lado, string> = {
  gastos: 'Para ver tus gastos necesitas internet.',
  compras: 'Para ver tus compras necesitas internet.',
};
export const COMO_SE_ANOTA = 'Una compra se anota en su producto, con «Llegó más».';
export const NO_MAS = 'No se pudieron traer más. Toca para probar otra vez.';

export const EN_QUE = '¿En qué gastaste?';
export const CUANTO = '¿Cuánto?';
export const CUANDO = '¿Cuándo fue?';
export const PARA_TOCAR = ['Luz', 'Agua', 'Internet', 'Alquiler', 'Pasajes', 'Bolsas'];
export const SIN_CONCEPTO = 'Escribe en qué gastaste.';
export const AVISO_DE_MONTO = {
  vacio: 'Escribe cuánto gastaste.',
  cero: `Debe ser de ${soles(1)} o más.`,
  alto: `Lo más que puedes anotar es ${soles(9_999_999)}.`,
  forma: 'Escribe el monto así: 10.50',
};
export const SIN_RESPUESTA =
  'No hay conexión con el servidor. Toca el botón otra vez: no se anota dos veces.';

export const PREGUNTA = '¿Quitar este gasto?';
export const DEJA_DE_SUMAR =
  'Deja de sumar en tus gastos. Si te equivocas, anótalo otra vez.';
export const SI_QUITAR = 'Sí, quitar';
export const QUITANDO = 'Quitando…';
export const NO = 'No';
export const SIN_RESPUESTA_AL_QUITAR =
  'No hay conexión con el servidor. Toca «Sí, quitar» otra vez.';
export const QUITASTE = 'Quitaste el gasto.';

export const anotado = ({ monto, concepto }: Gasto, repetido: boolean) =>
  repetido
    ? `Ya estaba anotado: ${soles(monto)} de ${concepto}.`
    : `Listo. Anotaste ${soles(monto)} de ${concepto}.`;

export const cuantosGastos = (n: number) => `${n} ${n === 1 ? 'gasto' : 'gastos'}`;
export const cuantasCompras = (n: number) => `${n} ${n === 1 ? 'compra' : 'compras'}`;
/** Bajo la suma de las compras; con 0, nada. */
export const sinLoPagado = (n: number) => (n > 0 ? `${n} sin lo que pagaste` : null);

export const cantidadDe = ({ cantidad, se_vende_por }: Compra) =>
  escribirCantidad(cantidad, se_vende_por);
export const pagadoDe = ({ pagado }: Compra) => (pagado == null ? '—' : soles(pagado));

/** «Este mes», «Noviembre» o «Diciembre de 2025». `mes`: «2026-12»; `hoy`: «2026-12-22». */
export function nombreDelMes(mes: string, hoy: string): string {
  if (hoy.startsWith(mes)) return 'Este mes';
  const nombre = MESES[Number(mes.slice(5, 7)) - 1]!;
  const conMayuscula = nombre.charAt(0).toUpperCase() + nombre.slice(1);
  return mes.slice(0, 4) === hoy.slice(0, 4) ? conMayuscula : `${conMayuscula} de ${mes.slice(0, 4)}`;
}

/** Lo que dice una lista sin nada. */
export function sinNada(lado: Lado, mes: string, hoy: string): string {
  const cuando = hoy.startsWith(mes)
    ? 'Este mes'
    : `En ${nombreDelMes(mes, hoy).toLowerCase()}`;
  return `${cuando} no anotaste ${lado}.`;
}

// ---------------------------------------------------------------- «Compra» (spec 023)

export const FALTA_LO_PAGADO = 'Falta lo que pagaste. Toca para escribirlo.';
export const laAnoto = ({ anoto }: Compra) => (anoto ? `La anotó ${anoto}` : null);

export const COMPRA = 'Compra';
export const CUANTO_PAGASTE = '¿Cuánto pagaste por todo?';
export const A_QUIEN = '¿A quién le compraste? (opcional)';
export const VALE_DESDE_AHORA =
  'Vale para lo que vendas desde ahora. Lo ya vendido no cambia.';
export const GUARDAR = 'Guardar';
export const VER_EL_PRODUCTO = 'Ver el producto';
export const ANULAR = 'Anular compra';
export const AVISO_DE_LO_PAGADO = {
  vacio: 'Escribe cuánto pagaste.',
  cero: `Debe ser de ${soles(1)} o más.`,
  alto: `Lo más que puedes anotar es ${soles(9_999_999)}.`,
  forma: 'Escribe el monto así: 10.50',
};
export const SIN_RESPUESTA_AL_GUARDAR =
  'No hay conexión con el servidor. Toca «Guardar» otra vez.';
export const completada = (compra: Compra) =>
  `Listo. Pagaste ${pagadoDe(compra)} por ${cantidadDe(compra)} de ${compra.nombre}.`;

export const PREGUNTA_ANULAR = '¿Anular esta compra?';
export const QUE_PASA_AL_ANULAR =
  'Se restan del stock, salvo que alguien lo haya contado después. El costo vuelve al de antes. No cambian el precio ni lo ya vendido, y no se puede deshacer.';
export const SI_ANULAR = 'Sí, anular';
export const ANULANDO = 'Anulando…';
export const SIN_RESPUESTA_AL_ANULAR =
  'No hay conexión con el servidor. Toca «Sí, anular» otra vez.';

export function anulada({ producto, resto }: CompraAnulada): string {
  if (!resto) {
    return 'Listo. El stock no cambió: lo contaron después, o ahora se vende de otra forma. Si la anotas otra vez, se va a sumar: después corrige cuánto hay.';
  }
  const { stock, se_vende_por: forma } = producto;
  // Bajo cero se dice como en el resto de la app: «faltan registrar 6».
  const hay =
    stock < 0
      ? textoDeStock({ ...producto, contado: true }).texto.toLowerCase()
      : `hay ${escribirCantidad(stock, forma)}`;
  return `Listo. Ahora la app dice que ${hay}. Si no es así, corrígelo en el producto.`;
}

// ---------------------------------------------------------------- «¿Cuándo fue?»

const DIA_MS = 24 * 60 * 60 * 1000;
const comoIso = (ms: number) => new Date(ms).toISOString().slice(0, 10);

/** El de Lima, según el celular. */
export const hoyDelCelular = () => comoIso(diaDeLima(Date.now()) * DIA_MS);

/** El día de al lado, o `null` si se saldría de las fechas que valen. */
export function diasVecinos(fecha: string, hoy: string) {
  // Vale desde el día 1 del mes pasado.
  const desde = comoIso(Date.UTC(Number(hoy.slice(0, 4)), Number(hoy.slice(5, 7)) - 2, 1));
  const dia = Date.parse(fecha);
  return {
    anterior: fecha > desde ? comoIso(dia - DIA_MS) : null,
    siguiente: fecha < hoy ? comoIso(dia + DIA_MS) : null,
  };
}

export const quitarDicho = ({ concepto, monto, fecha }: Gasto, hoy: string) =>
  `Quitar ${concepto}, ${soles(monto)}, ${nombreDelDia(fecha, hoy)}`;
