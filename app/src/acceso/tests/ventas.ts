// Lo que el servidor simulado de `apoyo.ts` sabe de ventas (spec 006, contrato/valores.md: «Lo
// que se cobra», «Al llegar», «Marcas» y «Hora»). No es una prueba y no importa nada de la app:
// suma y redondea por su cuenta.
import type { DatosVenta, Producto } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos». */
export const MENSAJE_VENTA = {
  ventaInvalida: 'Esta venta está vacía, es muy grande o quedaría en S/ 0.00.',
  ventaYaGuardada: 'Esta venta ya se había guardado con otros datos. Vale la primera.',
};

const MONTO_MAXIMO = 99_999_999;
const CINCO_MINUTOS = 5 * 60_000;

export type Marca = 'total_distinto' | 'precio_distinto' | 'forma_cambiada' | 'hora_corregida';

/** Una venta como quedó en el servidor. */
export type VentaDelServidor = {
  id: string;
  /** Tal como llegó la primera vez. */
  datos: DatosVenta;
  /** El que vale: lo calcula el servidor. */
  total: number;
  redondeo: number;
  hora: number;
  marcas: Marca[];
};

type Almacen = {
  buscar: (id: string) => Producto | undefined;
  /** El stock baja y sube la `version`, como con cualquier movimiento. */
  restar: (id: string, cantidad: number, venta: string) => void;
};

const fallo = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});

/** Lo que se compara al repetir una venta: todo menos `reloj`. */
function comparable({ lineas, pago, total, hora }: DatosVenta): string {
  return JSON.stringify([
    lineas.map((l) => [l.producto_id, l.modo, l.cantidad, l.precio]),
    [pago.medio, pago.medio === 'efectivo' ? pago.paga_con : null],
    total,
    hora,
  ]);
}

export function libroDeVentas({ buscar, restar }: Almacen) {
  const guardadas = new Map<string, VentaDelServidor>();

  return {
    ventas: () => [...guardadas.values()],

    vender(id: string, datos: DatosVenta): Respuesta {
      const { lineas, pago } = datos;
      const exacto = lineas.reduce((suma, l) => suma + l.cantidad * l.precio, 0);
      const redondeo = pago.medio === 'efectivo' ? exacto % 10 : 0;
      const total = exacto - redondeo;
      if (lineas.length < 1 || lineas.length > 200 || total < 1 || exacto > MONTO_MAXIMO) {
        return fallo(422, 'venta_invalida', MENSAJE_VENTA.ventaInvalida);
      }
      const responder = (status: number, vale: number): Respuesta => ({
        status,
        cuerpo: {
          id,
          total: vale,
          // Una vez cada uno, en el orden de las líneas y como están ahora.
          productos: [...new Set(lineas.map((l) => l.producto_id))].map((p) => buscar(p)),
        },
      });

      const anterior = guardadas.get(id);
      if (anterior) {
        return comparable(anterior.datos) === comparable(datos)
          ? responder(200, anterior.total)
          : fallo(409, 'venta_ya_guardada', MENSAJE_VENTA.ventaYaGuardada);
      }
      const suyos = lineas.map((l) => buscar(l.producto_id));
      if (suyos.some((p) => !p)) {
        return fallo(404, 'producto_no_existe', 'Ese producto ya no está en tu bodega.');
      }
      const ahora = Date.now();
      const hora = Math.min(ahora, ahora - (datos.reloj - datos.hora));
      const marcas: Marca[] = [];
      if (datos.total !== total) marcas.push('total_distinto');
      if (lineas.some((l, i) => suyos[i]!.se_vende_por === 'unidad' && suyos[i]!.precio !== l.precio)) {
        marcas.push('precio_distinto');
      }
      if (suyos.some((p) => p!.se_vende_por === 'kilo')) marcas.push('forma_cambiada');
      if (Math.abs(hora - datos.hora) > CINCO_MINUTOS) marcas.push('hora_corregida');
      guardadas.set(id, { id, datos, total, redondeo, hora, marcas });
      lineas.forEach((l, i) => {
        // Lo que pasó a kilo se cobra y no mueve stock.
        if (suyos[i]!.se_vende_por === 'unidad') restar(l.producto_id, l.cantidad, id);
      });
      return responder(201, total);
    },
  };
}
