// Los filtros de «Productos» y lo que dice cada fila (spec 017, contrato/valores.md).
import type { Producto } from '@mi-bodega/cliente';

import { diasParaVencer, type losAvisos, seAcaba } from '../avisos/avisos';
import { cuandoVence, NADA_SE_ACABA, NADA_VENCE } from '../avisos/textos';
import { textoDeStock } from '../calculo';
import { buscar } from './buscar';

/** En el orden en que salen. «Productos» se abre siempre en «Todos». */
export const FILTROS = ['todos', 'se_acaban', 'por_vencer'] as const;
export type Filtro = (typeof FILTROS)[number];

type Avisos = Pick<ReturnType<typeof losAvisos>, 'seAcaban' | 'vencen'>;

const NOMBRE_DE_FILTRO = { todos: 'Todos', se_acaban: 'Se acaban', por_vencer: 'Por vencer' };

/** «Se acaban · 6». En 0, y en «Todos», sin número. Buscar no lo cambia. */
export function textoDeFiltro(filtro: Filtro, { seAcaban, vencen }: Avisos): string {
  const cuantos = { todos: 0, se_acaban: seAcaban.length, por_vencer: vencen.length }[filtro];
  return cuantos ? `${NOMBRE_DE_FILTRO[filtro]} · ${cuantos}` : NOMBRE_DE_FILTRO[filtro];
}

/** La lista del filtro y de lo escrito. «Por vencer», por fecha; las demás, por nombre. */
export function filtrar(
  filtro: Filtro,
  texto: string,
  productos: Producto[],
  { seAcaban, vencen }: Avisos,
): Producto[] {
  if (filtro === 'todos') return buscar(productos, texto);
  if (filtro === 'se_acaban') return buscar(seAcaban, texto);
  const hallados = new Set(buscar(vencen, texto));
  return vencen.filter((p) => hallados.has(p));
}

/**
 * Lo que dice un filtro sin nada. `null`: lo de siempre («Todos», o hay algo escrito y no se
 * encontró).
 */
export function filtroVacio(filtro: Filtro, texto: string): string | null {
  if (filtro === 'todos' || texto.trim()) return null;
  return filtro === 'se_acaban' ? NADA_SE_ACABA : NADA_VENCE;
}

/** El stock de la tarjeta, en «Productos» y al buscar en «Inicio»: «Solo quedan 2», en rojo. */
export function stockDeTarjeta(producto: Producto): ReturnType<typeof textoDeStock> {
  const stock = textoDeStock(producto);
  return seAcaba(producto) && producto.stock > 0
    ? { texto: `Solo ${stock.texto.toLowerCase()}`, tono: 'alerta' }
    : stock;
}

/** En «Por vencer», en lugar del stock: «Vence en 3 días». */
export function venceEnFila(vence: string, hoy: string): string {
  const texto = cuandoVence(vence, hoy);
  return diasParaVencer(vence, hoy) > 1 ? `Vence ${texto.toLowerCase()}` : texto;
}
