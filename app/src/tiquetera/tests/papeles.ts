// Los papeles de contrato/papel.md y las ventas de las que salen (spec 028). No es una prueba. Los
// papeles están copiados de ahí letra por letra: ninguno sale de la función que se prueba.
//
// Cada venta va en tres formas: la que recibe el papel, la que guarda el celular y la que manda el
// servidor. Los montos se sumaron a mano.
import type { Pago, VentaDetalle } from '@mi-bodega/cliente';

import { centimos, gramos } from '../../calculo';
import type { Linea } from '../../ventas/lineas';
import type { PorEnviar } from '../../ventas/ventas';
import type { VentaDePapel } from '../papel';

type Modulos = {
  papel: typeof import('../papel');
  venta: typeof import('../venta');
};
/** Una función, para que si falta el archivo falle cada prueba y no todas a la vez. */
export const elPapel = () => jest.requireActual<Modulos['papel']>('../papel');
export const laVentaDelPapel = () => jest.requireActual<Modulos['venta']>('../venta');

export type Ancho = 32 | 48;
export type DelCelular = Pick<PorEnviar, 'lineas' | 'pago' | 'total' | 'hora'>;

/** El 22 de diciembre de 2026 en Lima, a esa hora. */
export const lima = (hora: string) => Date.parse(`2026-12-22T${hora}:00-05:00`);

const c = centimos;
export const efectivo = (paga_con: number): Pago => ({ medio: 'efectivo', paga_con });
export const YAPE: Pago = { medio: 'yape_plin' };
export const TARJETA: Pago = { medio: 'tarjeta' };

const renglon = (cuanto: string | null, nombre: string, importe: number) => ({
  cuanto,
  nombre,
  importe: c(importe),
});
let claves = 0;
const de = (nombre: string, precio: number) => ({
  clave: `clave-${++claves}`,
  producto_id: `producto-${claves}`,
  nombre,
  precio: c(precio),
});

export const ROSITA = 'Bodega Rosita';

// ---------------------------------------------------------------- CO-01

export const CO_01: VentaDePapel = {
  bodega: ROSITA,
  hora: lima('10:42'),
  anulada: null,
  lineas: [
    renglon('1 x', 'Leche Gloria 400 g', 450),
    renglon('3 x', 'Gaseosa 500 ml', 900),
    renglon('5 x', 'Pan francés', 150),
    renglon('0.571 kg', 'Papa amarilla', 200),
  ],
  montoExacto: c(1700),
  redondeo: c(0),
  total: c(1700),
  pago: efectivo(2000),
  vuelto: c(300),
};
/** La papa se pidió por 2 soles: los 571 gramos se calculan. */
export const CO_01_CELULAR: DelCelular = {
  lineas: [
    { ...de('Leche Gloria 400 g', 450), modo: 'unidad', cantidad: 1 },
    { ...de('Gaseosa 500 ml', 300), modo: 'unidad', cantidad: 3 },
    { ...de('Pan francés', 30), modo: 'unidad', cantidad: 5 },
    { ...de('Papa amarilla', 350), modo: 'monto', monto: c(200) },
  ],
  pago: efectivo(2000),
  total: c(1700),
  hora: lima('10:42'),
};
const alAnular = 'vuelve' as const;
export const CO_01_SERVIDOR: VentaDetalle = {
  id: '00000000-0000-4000-8000-000000000001',
  hora: lima('10:42'),
  lineas: [
    { modo: 'unidad', nombre: 'Leche Gloria 400 g', cantidad: 1, precio: 450, importe: 450, al_anular: alAnular },
    { modo: 'unidad', nombre: 'Gaseosa 500 ml', cantidad: 3, precio: 300, importe: 900, al_anular: alAnular },
    { modo: 'unidad', nombre: 'Pan francés', cantidad: 5, precio: 30, importe: 150, al_anular: alAnular },
    { modo: 'monto', nombre: 'Papa amarilla', gramos: 571, precio: 350, importe: 200, al_anular: alAnular },
  ],
  pago: efectivo(2000),
  monto_exacto: 1700,
  redondeo: 0,
  total: 1700,
  anulada: null,
};

export const PAPEL_CO_01_ANGOSTO = `
         Bodega Rosita          | negrita
    22/12/2026   10:42 a. m.    |
--------------------------------|
1 x Leche Gloria 400 g      4.50|
3 x Gaseosa 500 ml          9.00|
5 x Pan francés             1.50|
0.571 kg Papa amarilla      2.00|
--------------------------------|
TOTAL                   S/ 17.00| negrita
Pagó en efectivo           20.00|
Vuelto                      3.00|
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |`.slice(1);

export const PAPEL_CO_01_ANCHO = `
                 Bodega Rosita                  | negrita
            22/12/2026   10:42 a. m.            |
------------------------------------------------|
1 x Leche Gloria 400 g                      4.50|
3 x Gaseosa 500 ml                          9.00|
5 x Pan francés                             1.50|
0.571 kg Papa amarilla                      2.00|
------------------------------------------------|
TOTAL                                   S/ 17.00| negrita
Pagó en efectivo                           20.00|
Vuelto                                      3.00|
------------------------------------------------|
            ¡Gracias por su compra!             |
                                                |
            No es boleta ni factura.            |`.slice(1);

// ---------------------------------------------------------------- 677 g de papa

const PAPA_677: Linea = { ...de('Papa amarilla', 350), modo: 'peso', gramos: gramos(677) };

/** En efectivo, pagada con S/ 5.00 y sin anular. */
export const PAPA: VentaDePapel = {
  bodega: ROSITA,
  hora: lima('10:40'),
  anulada: null,
  lineas: [renglon('0.677 kg', 'Papa amarilla', 237)],
  montoExacto: c(237),
  redondeo: c(7),
  total: c(230),
  pago: efectivo(500),
  vuelto: c(270),
};
export const PAPA_CELULAR: DelCelular = {
  lineas: [PAPA_677],
  pago: efectivo(500),
  total: c(230),
  hora: lima('10:40'),
};
export const PAPA_SERVIDOR: VentaDetalle = {
  id: '00000000-0000-4000-8000-000000000002',
  hora: lima('10:40'),
  lineas: [
    { modo: 'peso', nombre: 'Papa amarilla', gramos: 677, precio: 350, importe: 237, al_anular: alAnular },
  ],
  pago: efectivo(500),
  monto_exacto: 237,
  redondeo: 7,
  total: 230,
};
export const PAPA_ANULADA: VentaDePapel = { ...PAPA, anulada: lima('11:05') };

export const PAPEL_PAPA_ANULADA = `
         Bodega Rosita          | negrita
    22/12/2026   10:40 a. m.    |
                                |
         VENTA ANULADA          | negrita
    22/12/2026   11:05 a. m.    |
--------------------------------|
0.677 kg Papa amarilla      2.37|
--------------------------------|
Suma                        2.37|
Redondeo                   -0.07|
TOTAL                    S/ 2.30| negrita
Pagó en efectivo            5.00|
Vuelto                      2.70|
--------------------------------|
    No es boleta ni factura.    |`.slice(1);

// ---------------------------------------------------------------- nombres difíciles

export const DETERGENTE = 'Detergente en polvo Bolívar Active Duo con olor floral 900 g';
export const BAZAR = 'Bodega y Bazar «El Señor de Milagros» 🙏';

/** 31.80 + 3.30 + 1.50 + 1.00 son S/ 37.60. */
export const DIFICIL: VentaDePapel = {
  bodega: BAZAR,
  hora: lima('23:59'),
  anulada: null,
  lineas: [
    renglon('2 x', DETERGENTE, 3180),
    renglon('0.15 kg', 'Queso', 330),
    renglon(null, 'Otro monto', 150),
    renglon('1 x', '🍫🍫', 100),
  ],
  montoExacto: c(3760),
  redondeo: c(0),
  total: c(3760),
  pago: YAPE,
  vuelto: null,
};
export const DIFICIL_CELULAR: DelCelular = {
  lineas: [
    { ...de(DETERGENTE, 1590), modo: 'unidad', cantidad: 2 },
    { ...de('Queso', 2200), modo: 'peso', gramos: gramos(150) },
    { clave: 'otro', modo: 'otro', monto: c(150) },
    { ...de('🍫🍫', 100), modo: 'unidad', cantidad: 1 },
  ],
  pago: YAPE,
  total: c(3760),
  hora: lima('23:59'),
};
export const DIFICIL_SERVIDOR: VentaDetalle = {
  id: '00000000-0000-4000-8000-000000000003',
  hora: lima('23:59'),
  lineas: [
    { modo: 'unidad', nombre: DETERGENTE, cantidad: 2, precio: 1590, importe: 3180, al_anular: alAnular },
    { modo: 'peso', nombre: 'Queso', gramos: 150, precio: 2200, importe: 330, al_anular: alAnular },
    { modo: 'otro', importe: 150 },
    { modo: 'unidad', nombre: '🍫🍫', cantidad: 1, precio: 100, importe: 100, al_anular: alAnular },
  ],
  pago: YAPE,
  monto_exacto: 3760,
  redondeo: 0,
  total: 3760,
  anulada: null,
};

export const PAPEL_DIFICIL_ANGOSTO = `
  Bodega y Bazar "El Señor de   | negrita
           Milagros"            | negrita
    22/12/2026   11:59 p. m.    |
--------------------------------|
2 x Detergente en polvo    31.80|
  Bolívar Active Duo con        |
  olor floral 900 g             |
0.15 kg Queso               3.30|
Otro monto                  1.50|
1 x Producto                1.00|
--------------------------------|
TOTAL                   S/ 37.60| negrita
Pagó con Yape o Plin            |
--------------------------------|
    ¡Gracias por su compra!     |
                                |
    No es boleta ni factura.    |`.slice(1);

export const PAPEL_DIFICIL_ANCHO = `
     Bodega y Bazar "El Señor de Milagros"      | negrita
            22/12/2026   11:59 p. m.            |
------------------------------------------------|
2 x Detergente en polvo Bolívar Active Duo 31.80|
  con olor floral 900 g                         |
0.15 kg Queso                               3.30|
Otro monto                                  1.50|
1 x Producto                                1.00|
------------------------------------------------|
TOTAL                                   S/ 37.60| negrita
Pagó con Yape o Plin                            |
------------------------------------------------|
            ¡Gracias por su compra!             |
                                                |
            No es boleta ni factura.            |`.slice(1);

// ---------------------------------------------------------------- la prueba

export const PAPEL_DE_PRUEBA = `
         Bodega Rosita          | negrita
      Esto es una prueba.       |
--------------------------------|
1  ¿Compró maíz, piña y café?   | letras 1
2  ¿Compró maíz, piña y café?   | letras 2
3  ¿Compró maíz, piña y café?   | letras 3
--------------------------------|`.slice(1);

// ---------------------------------------------------------------- otras ventas

/** Una venta con Yape de una sola línea, para mirar un nombre. */
export const conNombres = (
  bodega: string,
  nombre: string,
  { cuanto = '1 x', importe = 100 }: { cuanto?: string | null; importe?: number } = {},
): VentaDePapel => ({
  bodega,
  hora: lima('10:42'),
  anulada: null,
  lineas: [renglon(cuanto, nombre, importe)],
  montoExacto: c(importe),
  redondeo: c(0),
  total: c(importe),
  pago: YAPE,
  vuelto: null,
});

/** papel.md, «Lo más largo que puede salir»: 200 líneas de `9999 x` y S/ 999999.99. */
export const laMasLarga = (nombre: string): VentaDePapel => ({
  ...CO_01,
  lineas: Array.from({ length: 200 }, () => renglon('9999 x', nombre, 99_999_999)),
  montoExacto: c(99_999_999),
  total: c(99_999_999),
  pago: efectivo(99_999_999),
  vuelto: c(0),
});

/** El identificador de la venta `n`, para la fila. */
export const idDe = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
