import { useSyncExternalStore } from 'react';

import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';
import { esDueno } from './rol';

/**
 * Si quien entró es el dueño, para una pantalla que ya tiene abiertas sus ventas. `null`: todavía no se sabe,
 * y ante la duda no se enseña nada del dueño.
 */
export function useEsDueno(): boolean | null {
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  return sesion ? esDueno(sesion) : null;
}
