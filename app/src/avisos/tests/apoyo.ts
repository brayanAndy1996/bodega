// Apoyo de las pruebas de la spec 017 (contrato/valores.md). No es una prueba. Los productos, los
// textos y las cifras están escritos a mano desde la tabla «Qué se avisa».
import type { Producto } from '@mi-bodega/cliente';

import { unProducto } from '../../productos/tests/datos';

/** «Hoy es martes 22 de diciembre de 2026». */
export const EL_22 = '2026-12-22';

const p = (n: number, nombre: string, stock: number, cambios: Partial<Producto> = {}) =>
  unProducto(n, { nombre, stock, contado: true, ...cambios });
const kilo = { se_vende_por: 'kilo' } as const;

export const ARROZ = p(101, 'Arroz Costeño 1 kg', 0);
export const ATUN = p(102, 'Atún', 10, { vence: '2027-01-07' });
export const GALLETAS = p(103, 'Galletas Soda x 6', 15, { minimo: 15 });
export const GASEOSA = p(104, 'Gaseosa 500 ml', 2, { minimo: 5 });
export const HUEVO = p(105, 'Huevo', -14, { contado: false, vence: '2026-12-22' });
export const JUGO = p(106, 'Jugo de manzana 1 L', 6, { vence: '2026-12-21' });
export const LECHE = p(107, 'Leche Gloria 400 g', 24);
export const MANTEQUILLA = p(108, 'Mantequilla', 1, { minimo: 2, vence: '2026-12-20' });
export const PAN = p(109, 'Pan francés', -2, { vence: '2026-12-23' });
export const PAPA = p(110, 'Papa amarilla', 2500, { ...kilo, minimo: 3000 });
export const QUESO = p(111, 'Queso fresco', 3000, { ...kilo, vence: '2026-12-25' });
export const SALSA = p(112, 'Salsa de tomate 160 g', 9, { minimo: 8 });
export const VELA = p(113, 'Vela misionera', 0, { contado: false, minimo: 5 });
export const YOGURT = p(114, 'Yogurt', 4, { vence: '2027-01-06' });

/** La tabla entera, en un orden revuelto: el de las listas no puede salir del de entrada. */
export const TABLA: Producto[] = [
  YOGURT, PAPA, VELA, GASEOSA, MANTEQUILLA, ATUN, HUEVO, SALSA, ARROZ, QUESO, LECHE, PAN, JUGO,
  GALLETAS,
];
/** «Se están acabando», 6. */
export const SE_ACABAN = [ARROZ, PAN, GALLETAS, GASEOSA, MANTEQUILLA, PAPA];
/** «Vencimientos», 5. */
export const VENCEN = [MANTEQUILLA, JUGO, HUEVO, QUESO, YOGURT];

export const TXT = {
  nadaSeAcaba: 'No se está acabando nada.',
  nadaVence: 'Nada vence en los próximos 15 días.',
  consejo:
    'Pon la fecha de vencimiento al registrar un producto y la app te avisa 15 días antes.',
  enviar: 'Enviar lista de compras',
  necesita: 'Necesita internet',
  dosSinContar: '2 productos están sin contar. Cuéntalos y la app te avisará.',
  unoSinContar: '1 producto está sin contar. Cuéntalo y la app te avisará.',
  noPudoCerrar: 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.',
  vacia: 'Todavía no tienes productos.',
  vaciaDetalle: 'Escanea el primero o escríbelo.',
};
