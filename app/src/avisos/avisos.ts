// Qué se avisa (spec 017, contrato/valores.md). Lo calcula el celular con su lista.
import type { Producto } from '@mi-bodega/cliente';

import { buscar } from '../productos/buscar';

const DIA_MS = 24 * 60 * 60 * 1000;
export const DIAS_DE_AVISO = 15;

/** Los dos días, «2026-12-22». Negativo: ya pasó. */
export const diasParaVencer = (vence: string, hoy: string): number =>
  (Date.parse(vence) - Date.parse(hoy)) / DIA_MS;

/** `productos` lleva el stock que se ve. Uno sin contar no se sabe si se acaba. */
export const seAcaba = (p: Producto): boolean => p.contado && p.stock <= (p.minimo ?? 0);

/** Vence pronto, o ya venció, y puede quedar algo. */
export const porVencer = (p: Producto, hoy: string): boolean =>
  p.vence != null &&
  diasParaVencer(p.vence, hoy) <= DIAS_DE_AVISO &&
  (p.stock > 0 || !p.contado);

export function losAvisos(productos: Producto[], hoy: string) {
  // Por nombre, como en «Productos»; lo que se ordena después lo conserva.
  const acaban = buscar(productos.filter(seAcaba), '');
  const seAcaban = [
    ...acaban.filter((p) => p.stock <= 0),
    ...acaban.filter((p) => p.stock > 0),
  ];
  const vencen = buscar(
    productos.filter((p) => porVencer(p, hoy)),
    '',
  ).sort((a, b) => diasParaVencer(a.vence!, b.vence!));
  return {
    seAcaban,
    vencen,
    /** Productos distintos: el que está en las dos listas cuenta una vez. */
    cuantos: new Set([...seAcaban, ...vencen].map((p) => p.id)).size,
    sinContar: productos.filter((p) => !p.contado).length,
  };
}
