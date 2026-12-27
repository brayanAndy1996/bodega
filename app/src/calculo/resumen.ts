// Las cuentas de las pantallas del resumen (spec 015; contrato/valores.md, «En el celular»).
import { centimos, type Centimos } from './tipos';

const ALTO_MAYOR = 88;
/** Para que un día con ventas se vea. En 0 no hay barra. */
const ALTO_MINIMO = 4;

/** El alto de cada barra, en puntos: la del día que más vendió mide 88. La mitad sube. */
export function alturas(vendidos: Centimos[]): number[] {
  const mayor = Math.max(0, ...vendidos);
  return vendidos.map((vendido) =>
    vendido > 0 ? Math.max(ALTO_MINIMO, Math.round((vendido * ALTO_MAYOR) / mayor)) : 0,
  );
}

/** Lo que se muestra de una ganancia, sin signo: bajo cero es pérdida y lo dice la palabra. */
export const sinSigno = (ganancia: number): Centimos => centimos(Math.abs(ganancia));
