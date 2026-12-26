import { useSyncExternalStore } from 'react';

import { type Entrega, verEntrega } from './entrega';
import { suscribirVentas } from './ventas';

/** En qué va la entrega de un celular sin sesión. `null`: no hay nada que decir. */
export const useEntrega = (): Entrega | null => useSyncExternalStore(suscribirVentas, verEntrega);
