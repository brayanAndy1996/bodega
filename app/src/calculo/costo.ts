import type { Costo } from '@mi-bodega/cliente';

import { dividirRedondeando } from './calculo';
import { centimos, entero, type Centimos } from './tipos';

/** Regla 6: cantidad × lo pagado ÷ lo que llegó, redondeado al céntimo. */
export function costoDe(cantidad: number, costo: Costo): Centimos {
  const total = entero(cantidad, 'cantidad') * entero(costo.pagado, 'lo pagado');
  return centimos(dividirRedondeando(total, entero(costo.cantidad, 'lo que llegó')));
}

/** `costo` es el de uno, ya redondeado: así lo que se ve siempre cuadra. */
export function ganancia(
  precio: Centimos,
  costo: Centimos,
): { tipo: 'gana' | 'pierde' | 'igual'; monto: Centimos } {
  const tipo = precio > costo ? 'gana' : precio < costo ? 'pierde' : 'igual';
  return { tipo, monto: centimos(Math.abs(precio - costo)) };
}
