// Quién puede empezar una venta sin internet (spec 007; plan.md, «Valores exactos», «Permiso»).
import type { Conexion } from '../productos/catalogo';

export type Permiso =
  /** `hasta`: cuándo deja de poder. Solo desde las 48 horas. */
  | { estado: 'puede'; hasta: number | null }
  /** Lleva 3 días sin conectarse. */
  | { estado: 'sin_contacto' }
  /** El celular está más atrasado que antes. */
  | { estado: 'reloj' };

const HORA_MS = 60 * 60 * 1000;
const AVISA_A_LAS = 48 * HORA_MS;
const VENCE_A_LAS = 72 * HORA_MS;
const ATRASO_PERMITIDO = 10 * 60 * 1000;

/** `sinInternet`: el último intento falló por conexión. Sin eso no se bloquea nunca. */
export function permisoDe(
  conexion: Conexion | null,
  sinInternet: boolean,
  ahora: number,
): Permiso {
  if (!sinInternet || !conexion) return { estado: 'puede', hasta: null };
  const { contacto, visto } = conexion;
  if (ahora - contacto >= VENCE_A_LAS) return { estado: 'sin_contacto' };
  if (visto - ahora > ATRASO_PERMITIDO) return { estado: 'reloj' };
  return {
    estado: 'puede',
    hasta: ahora - contacto >= AVISA_A_LAS ? contacto + VENCE_A_LAS : null,
  };
}
