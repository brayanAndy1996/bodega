// Lo que el servidor simulado de `apoyo.ts` contesta en las dos rutas del resumen (spec 015). No es una
// prueba y no importa nada de la app.
//
// El simulado no suma nada: la prueba pone `servidor.resumen` con sus cifras, escritas a mano. Sin
// ponerlo, las dos rutas se quedan sin conexión, y así las pruebas de antes ven la app sin cifras. Con
// `servidor.esVendedor`, la del dueño da 403.
import type { MasVendido, Periodo, ResumenDueno } from '@mi-bodega/cliente';

import { idDeProducto } from '../../productos/tests/datos';

export const vendidoDe = (
  n: number,
  nombre: string,
  importe: number,
  cuanto: { unidades?: number; gramos?: number },
): MasVendido => ({
  producto_id: idDeProducto(n),
  nombre,
  unidades: 0,
  gramos: 0,
  ...cuanto,
  importe,
});

/** Los números son los de los productos de `ventas/tests/ventas.ts` y `productos/tests/stock.ts`. */
export const LECHE_VENDIDA = (unidades: number, importe: number) =>
  vendidoDe(40, 'Leche Gloria 400 g', importe, { unidades });
export const QUESO_VENDIDO = (gramos: number, importe: number) =>
  vendidoDe(41, 'Queso fresco', importe, { gramos });
export const PAPA_VENDIDA = (gramos: number, importe: number) =>
  vendidoDe(21, 'Papa amarilla', importe, { gramos });
/** No están en el catálogo de las pruebas. */
export const SALSA_VENDIDA = vendidoDe(71, 'Salsa de tomate', 840, { unidades: 3 });
export const GASEOSA_VENDIDA = vendidoDe(23, 'Gaseosa 500 ml', 600, { unidades: 2 });

/** Contrato/valores.md, «El martes de la bodega»: el 22 de diciembre de 2026. En céntimos. */
export function elMartes(): ResumenDueno {
  const de_hoy: Periodo = {
    desde: '2026-12-22',
    ventas: 5,
    vendido: 5750,
    fiado: 1500,
    efectivo: 2470,
    de_pagos: 850,
    devuelto: 230,
    mas_vendidos: [LECHE_VENDIDA(5, 2250), SALSA_VENDIDA, GASEOSA_VENDIDA],
  };
  const de_7_dias: Periodo = {
    desde: '2026-12-16',
    ventas: 18,
    vendido: 46670,
    fiado: 2357,
    efectivo: 26760,
    de_pagos: 850,
    devuelto: 0,
    mas_vendidos: [
      QUESO_VENDIDO(13301, 29263),
      LECHE_VENDIDA(29, 13050),
      PAPA_VENDIDA(3126, 1094),
    ],
  };
  const del_mes: Periodo = {
    desde: '2026-12-01',
    ventas: 20,
    vendido: 100000,
    fiado: 2357,
    efectivo: 66590,
    de_pagos: 850,
    devuelto: 0,
    mas_vendidos: [
      QUESO_VENDIDO(31406, 69093),
      LECHE_VENDIDA(59, 26550),
      PAPA_VENDIDA(3126, 1094),
    ],
  };
  const dias = [6120, 5040, 7980, 8750, 5400, 7630, 5750].map((vendido, i) => ({
    dia: `2026-12-${16 + i}`,
    vendido,
  }));
  return {
    resumen: { hoy: '2026-12-22', de_hoy, de_7_dias, del_mes, dias },
    de_hoy: { ganancia: 1425, sin_costo: 490, gastos: 1200 },
    de_7_dias: { ganancia: 12660, sin_costo: 490, gastos: 2650 },
    del_mes: { ganancia: 27432, sin_costo: 490, gastos: 46290 },
  };
}

/**
 * El martes con otro «hoy»: su periodo y su ganancia cambian, y el último de los siete días pasa a ser
 * lo vendido en él. Los otros dos periodos quedan como estaban.
 */
export function conHoy(
  hoy: Partial<Periodo>,
  ganancia: number | null = 1425,
  sinCosto = 490,
): ResumenDueno {
  const martes = elMartes();
  const de_hoy = { ...martes.resumen.de_hoy, ...hoy };
  const dias = martes.resumen.dias.map((d, i) =>
    i === 6 ? { ...d, vendido: de_hoy.vendido } : d,
  );
  return {
    ...martes,
    resumen: { ...martes.resumen, de_hoy, dias },
    de_hoy: { ...martes.de_hoy, ganancia, sin_costo: sinCosto },
  };
}
