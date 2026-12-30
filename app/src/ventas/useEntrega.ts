import { useSyncExternalStore } from 'react';

import { type Entrega, verEntrega } from './entrega';
import { type Quedaron, suscribirVentas, verQuedaron } from './ventas';

/** En qué va la entrega de un celular sin sesión. `null`: no hay nada que decir. */
export const useEntrega = (): Entrega | null => useSyncExternalStore(suscribirVentas, verEntrega);

/** Cómo terminó el último intento, con sesión o sin ella, lo haya pedido alguien o no. `null`: ninguno. */
export const useQuedaron = (): Quedaron | null =>
  useSyncExternalStore(suscribirVentas, verQuedaron);
