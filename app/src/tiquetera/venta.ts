// De una venta del celular o del servidor a la que se imprime (spec 028; plan.md, «Contratos»). Las
// dos dan el mismo papel, y nada de lo que no va en él pasa de aquí: ni costos ni identificadores.
import type { Pago, VentaDetalle } from '@mi-bodega/cliente';

import { centimos, cuentaDe, escribirCantidad, vuelto, type Centimos } from '../calculo';
import { gramosDe, importeDe, nombreDe, type Linea } from '../ventas/lineas';
import type { PorEnviar } from '../ventas/ventas';
import type { VentaDePapel } from './papel';

const unidades = (cantidad: number) => `${cantidad} x`;
const peso = (gramos: number) => escribirCantidad(gramos, 'kilo');

function cuantoDe(linea: Linea): string | null {
  if (linea.modo === 'unidad') return unidades(linea.cantidad);
  const gramos = gramosDe(linea);
  return gramos === null ? null : peso(gramos);
}

function lineaGuardada(linea: VentaDetalle['lineas'][number]): VentaDePapel['lineas'][number] {
  const importe = centimos(linea.importe);
  if (linea.modo === 'otro') return { cuanto: null, nombre: 'Otro monto', importe };
  const cuanto = linea.modo === 'unidad' ? unidades(linea.cantidad) : peso(linea.gramos);
  return { cuanto, nombre: linea.nombre, importe };
}

/** `null`: no pagó en efectivo, o pagó menos que el total del servidor. */
function vueltoDe(total: Centimos, pago: Pago): Centimos | null {
  if (pago.medio !== 'efectivo') return null;
  const { tipo, monto } = vuelto(total, centimos(pago.paga_con));
  return tipo === 'vuelto' ? monto : null;
}

export function deEsteCelular(
  bodega: string,
  { lineas, pago, total, hora }: Pick<PorEnviar, 'lineas' | 'pago' | 'total' | 'hora'>,
): VentaDePapel {
  const { montoExacto, redondeo } = cuentaDe(lineas.map(importeDe), pago.medio);
  return {
    bodega,
    hora,
    anulada: null,
    lineas: lineas.map((linea) => ({
      cuanto: cuantoDe(linea),
      nombre: nombreDe(linea),
      importe: importeDe(linea),
    })),
    montoExacto,
    redondeo,
    total,
    pago,
    vuelto: vueltoDe(total, pago),
  };
}

export function delServidor(bodega: string, venta: VentaDetalle): VentaDePapel {
  const total = centimos(venta.total);
  return {
    bodega,
    hora: venta.hora,
    anulada: venta.anulada ?? null,
    lineas: venta.lineas.map(lineaGuardada),
    montoExacto: centimos(venta.monto_exacto),
    redondeo: centimos(venta.redondeo),
    total,
    pago: venta.pago,
    vuelto: vueltoDe(total, venta.pago),
  };
}
