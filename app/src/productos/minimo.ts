// «Avísame cuando queden» (spec 017, contrato/valores.md).
import type { Producto } from '@mi-bodega/cliente';

import { fechaEnPalabras } from '../avisos/textos';
import { escribirCantidad, leerCantidad } from '../calculo';
import { avisoDeCantidad } from './textos';

type Forma = Producto['se_vende_por'];

export const MINIMO = 'Avísame cuando queden (opcional)';
export const UNIDAD_DEL_MINIMO: Record<Forma, string> = { unidad: 'unidades', kilo: 'kilos' };
export const SIN_MINIMO = 'Si lo dejas vacío, te avisa cuando se acabe.';

/** Al pasar de unidad a kilo, o al revés, la casilla se vacía y dice esto. */
export const OTRA_VEZ_EL_MINIMO: Record<Forma, string> = {
  unidad: 'Escribe otra vez con cuántas unidades te avisa.',
  kilo: 'Escribe otra vez con cuántos kilos te avisa.',
};

/** Se escribe como una cantidad. `minimo`: unidades o gramos; `null`, vacío. */
export function leerMinimo(
  texto: string,
  forma: Forma,
): { minimo: number | null } | { aviso: string } {
  const leido = leerCantidad(texto, forma, 'hay');
  if (leido === 'vacio') return { minimo: null };
  if (leido === 0) {
    return {
      aviso:
        forma === 'kilo'
          ? 'Escribe más de 0, o déjalo vacío.'
          : 'Escribe 1 o más, o déjalo vacío.',
    };
  }
  return typeof leido === 'number'
    ? { minimo: leido }
    : { aviso: avisoDeCantidad(leido, forma, 'hay') };
}

/** Como va en la casilla, que ya dice «unidades» o «kilos». */
export const minimoEnCasilla = (minimo: number | null | undefined, forma: Forma) =>
  minimo == null ? '' : escribirCantidad(minimo, forma).replace(' kg', '');

/** Lo que se añade a «Ahora está así: …» si otro celular cambió el producto. */
export function avisosDeAhora({
  minimo,
  vence,
  se_vende_por: forma,
}: Pick<Producto, 'minimo' | 'vence' | 'se_vende_por'>): string {
  const conMinimo = minimo == null ? '' : `, avisa con ${escribirCantidad(minimo, forma)}`;
  return `${conMinimo}${vence ? `, vence el ${fechaEnPalabras(vence)}` : ''}`;
}
