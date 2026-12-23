// Apoyo de las pruebas de la lista y la anulación (spec 009). No es una prueba. Sirve con y sin
// pantallas: ventas que ya están en el servidor, de cualquier día, y lo que piden las rutas nuevas.
// Quien lo use declara los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes
// simulados.
import type { DatosVenta, Pago, VentaDetalle } from '@mi-bodega/cliente';

import type { instalarServidor } from '../../acceso/tests/apoyo';
import { idDeVenta } from './archivos';
import { comoViajan, efectivo, type Pedida, YAPE } from './ventas';

type Servidor = ReturnType<typeof instalarServidor>;

/** `hechas.ts` entero: abrir y anular una venta ya hecha. */
export type Hechas = typeof import('../hechas');
/** Una función, para que si falta el archivo falle cada prueba y no todas a la vez. */
export const lasHechas = () => jest.requireActual<Hechas>('../hechas');

/** El martes 22 de diciembre de 2026, 10:42 a. m. en Lima. */
export const AHORA = Date.parse('2026-12-22T15:42:00Z');
export const MINUTO = 60_000;
export const DIA_MS = 24 * 60 * MINUTO;


/** Lo que viaja de una venta. El total lo pone la prueba, para no calcularlo con lo que se prueba. */
export const datosDe = (
  total: number,
  pedidas: Pedida[],
  hora = Date.now(),
  pago: Pago = YAPE,
): DatosVenta => ({ lineas: comoViajan(...pedidas), pago, total, hora, reloj: Date.now() });

/** La venta `n` ya está en el servidor desde esa hora. Devuelve su identificador. */
export function yaVendida(
  servidor: Servidor,
  n: number,
  total: number,
  pedidas: Pedida[],
  { hora = Date.now(), pago = YAPE }: { hora?: number; pago?: Pago } = {},
): string {
  servidor.yaTenia(idDeVenta(n), datosDe(total, pedidas, hora, pago));
  return idDeVenta(n);
}

/** `cuantas` de S/ 1.00 con Yape, una por segundo; la más nueva es la última, a esa hora. */
export function muchasVentas(servidor: Servidor, cuantas: number, hasta = Date.now()): string[] {
  return Array.from({ length: cuantas }, (_, i) =>
    yaVendida(servidor, i + 1, 100, [['otro', 100]], { hora: hasta - (cuantas - 1 - i) * 1000 }),
  );
}

/** El detalle de una venta inventada, para lo que solo mira los textos. */
export const unDetalle = (cambios: Partial<VentaDetalle> = {}): VentaDetalle => ({
  id: idDeVenta(1),
  hora: AHORA,
  lineas: [],
  pago: efectivo(230),
  monto_exacto: 237,
  redondeo: 7,
  total: 230,
  anulada: null,
  ...cambios,
});

/** Una línea ya guardada de ese producto: aquí solo importan su nombre y qué pasa al anular. */
export const guardadaDe = (
  nombre: string,
  al_anular: 'vuelve' | 'vuelve_y_se_conto' | 'no_vuelve' = 'vuelve',
): VentaDetalle['lineas'][number] => ({
  modo: 'unidad',
  nombre,
  cantidad: 1,
  precio: 100,
  importe: 100,
  al_anular,
});
export const OTRO_MONTO: VentaDetalle['lineas'][number] = { modo: 'otro', importe: 100 };
