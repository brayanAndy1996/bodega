// Quién abrió la sesión (spec 023; contrato/valores.md, «Lo que no ve un vendedor»). Solo elige qué pedir y qué
// enseñar: el permiso lo da siempre el servidor.
import type { SesionAbierta } from '@mi-bodega/cliente';

/** Lo mismo que dice el servidor con `solo_dueno`, para decirlo sin preguntarle. */
export const SOLO_EL_DUENO = 'Eso solo lo puede ver el dueño.';

/** Sin `rol`, es de antes de que hubiera vendedores: un dueño. Uno que la app no conoce no lo es. */
export const esDueno = ({ rol }: Pick<SesionAbierta, 'rol'>): boolean =>
  rol === undefined || rol === 'dueno';
