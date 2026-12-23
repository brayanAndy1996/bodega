// Lo que el servidor simulado de `apoyo.ts` sabe de ventas (specs 006 y 008, contrato/valores.md:
// «Lo que se cobra», «Las cuatro líneas», «Topes», «Al llegar», «Marcas» y «Hora»). No es una
// prueba y no importa nada de la app: suma, pesa y redondea por su cuenta. Que lo haga bien lo
// comprueba `ventas/servidor-simulado.test.ts` con los vectores.
import type { DatosVenta, Producto } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos». */
export const MENSAJE_VENTA = {
  ventaInvalida: 'Esta venta está vacía, es muy grande o quedaría en S/ 0.00.',
  ventaYaGuardada: 'Esta venta ya se había guardado con otros datos. Vale la primera.',
};

const MONTO_MAXIMO = 99_999_999;
const CINCO_MINUTOS = 5 * 60_000;
/** valores.md (008), «Topes». */
const TOPE = { cantidad: 9_999, gramos: 999_999, monto: 9_999_999 };

export type LineaQueLlega = DatosVenta['lineas'][number];

/** Al entero más cercano y la mitad sube, sin decimales en ningún paso. */
const dividir = (dividendo: bigint, divisor: bigint) =>
  Number((2n * dividendo + divisor) / (2n * divisor));

/** Regla 2. */
export const importeDePeso = (gramos: number, precio: number) =>
  dividir(BigInt(gramos) * BigInt(precio), 1000n);
/** Regla 3. */
export const gramosDeMonto = (monto: number, precio: number) =>
  Math.max(1, dividir(BigInt(monto) * 1000n, BigInt(precio)));

/** Lo que el servidor saca de una línea; `gramos` es nulo si no pesa. */
export function calcular(l: LineaQueLlega): { importe: number; gramos: number | null } {
  switch (l.modo) {
    case 'unidad':
      return { importe: l.cantidad * l.precio, gramos: null };
    case 'peso':
      return { importe: importeDePeso(l.gramos, l.precio), gramos: l.gramos };
    case 'monto':
      return { importe: l.monto, gramos: gramosDeMonto(l.monto, l.precio) };
    case 'otro':
      return { importe: l.monto, gramos: null };
  }
}

const CAMPOS: Record<LineaQueLlega['modo'], string[]> = {
  unidad: ['cantidad', 'modo', 'precio', 'producto_id'],
  peso: ['gramos', 'modo', 'precio', 'producto_id'],
  monto: ['modo', 'monto', 'precio', 'producto_id'],
  otro: ['modo', 'monto'],
};

/** Los campos de su modo, ni uno más, y sus números enteros. */
function seEntiende(l: LineaQueLlega): boolean {
  const suyos = (CAMPOS as Record<string, string[] | undefined>)[l.modo];
  return (
    suyos?.join() === Object.keys(l).sort().join() &&
    Object.values(l).every((v) => typeof v === 'string' || Number.isSafeInteger(v))
  );
}

/** Los topes de una línea, y que no salga en S/ 0.00. */
function cabe(l: LineaQueLlega): boolean {
  const va = (valor: number, hasta: number) => valor >= 1 && valor <= hasta;
  if (l.modo !== 'otro' && !va(l.precio, TOPE.monto)) return false;
  if (l.modo === 'unidad') return va(l.cantidad, TOPE.cantidad);
  if (l.modo === 'peso') return va(l.gramos, TOPE.gramos) && calcular(l).importe >= 1;
  return va(l.monto, TOPE.monto) && (calcular(l).gramos ?? 1) <= TOPE.gramos;
}

export type Marca = 'total_distinto' | 'precio_distinto' | 'forma_cambiada' | 'hora_corregida';

/** Una línea como la guarda el servidor: `cantidad` son unidades o gramos, según su `modo`. */
export type LineaDelServidor = {
  modo: LineaQueLlega['modo'];
  producto_id: string | null;
  nombre: string;
  cantidad: number | null;
  precio: number | null;
  importe: number;
  /** Movió stock. */
  movio: boolean;
};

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
  lineas: LineaDelServidor[];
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

/** Lo que se compara al repetir una venta: todo menos `reloj`. El modo también (008). */
function comparable({ lineas, pago, total, hora }: DatosVenta): string {
  return JSON.stringify([
    lineas.map((l) => Object.entries(l).sort(([a], [b]) => (a < b ? -1 : 1))),
    [pago.medio, pago.medio === 'efectivo' ? pago.paga_con : null],
    total,
    hora,
  ]);
}

const productoDe = (l: LineaQueLlega) => (l.modo === 'otro' ? null : l.producto_id);
const formaDe = (l: LineaQueLlega): Producto['se_vende_por'] =>
  l.modo === 'unidad' ? 'unidad' : 'kilo';

export function libroDeVentas({ buscar, restar }: Almacen) {
  const guardadas = new Map<string, VentaDelServidor>();

  return {
    ventas: () => [...guardadas.values()],

    vender(id: string, datos: DatosVenta): Respuesta {
      const { lineas, pago } = datos;
      if (!lineas.every(seEntiende)) {
        return fallo(
          400,
          'pedido_invalido',
          'La app envió algo que el servidor no entiende. Actualiza la app.',
        );
      }
      if (!lineas.every(cabe)) return fallo(422, 'venta_invalida', MENSAJE_VENTA.ventaInvalida);
      const cuentas = lineas.map(calcular);
      const exacto = cuentas.reduce((suma, { importe }) => suma + importe, 0);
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
          productos: [...new Set(lineas.map(productoDe).filter((p) => p !== null))].map((p) =>
            buscar(p),
          ),
        },
      });

      const anterior = guardadas.get(id);
      if (anterior) {
        return comparable(anterior.datos) === comparable(datos)
          ? responder(200, anterior.total)
          : fallo(409, 'venta_ya_guardada', MENSAJE_VENTA.ventaYaGuardada);
      }
      const suyos = lineas.map((l) => {
        const suyo = productoDe(l);
        return suyo === null ? null : buscar(suyo);
      });
      if (suyos.includes(undefined)) {
        return fallo(404, 'producto_no_existe', 'Ese producto ya no está en tu bodega.');
      }
      const guardar: LineaDelServidor[] = lineas.map((l, i) => {
        const { importe, gramos } = cuentas[i]!;
        return {
          modo: l.modo,
          producto_id: productoDe(l),
          nombre: suyos[i]?.nombre ?? 'Otro monto',
          cantidad: l.modo === 'unidad' ? l.cantidad : gramos,
          precio: l.modo === 'otro' ? null : l.precio,
          importe,
          // Lo que se vende ahora de la otra forma se cobra y no mueve stock.
          movio: suyos[i]?.se_vende_por === formaDe(l),
        };
      });
      const ahora = Date.now();
      const hora = Math.min(ahora, ahora - (datos.reloj - datos.hora));
      const marcas: Marca[] = [];
      if (datos.total !== total) marcas.push('total_distinto');
      if (guardar.some((l, i) => l.movio && suyos[i]!.precio !== l.precio)) {
        marcas.push('precio_distinto');
      }
      if (guardar.some((l) => l.producto_id !== null && !l.movio)) marcas.push('forma_cambiada');
      if (Math.abs(hora - datos.hora) > CINCO_MINUTOS) marcas.push('hora_corregida');
      guardadas.set(id, { id, datos, total, redondeo, hora, marcas, lineas: guardar });
      for (const l of guardar) if (l.movio) restar(l.producto_id!, l.cantidad!, id);
      return responder(201, total);
    },
  };
}
