// Lo que el servidor simulado de `apoyo.ts` sabe de ventas (specs 006 y 008, contrato/valores.md:
// «Lo que se cobra», «Las cuatro líneas», «Topes», «Al llegar», «Marcas» y «Hora»; spec 009: «Al
// anular», «Qué vuelve» y «La lista»; spec 010: «Vender fiado», con `clientes.ts`; spec 011:
// «Anular una venta fiada»). No es una prueba y no importa nada de la app: suma, pesa y redondea por
// su cuenta. Que lo haga bien lo comprueban `ventas/servidor-simulado.test.ts`, con los vectores,
// `ventas/servidor-anula.test.ts`, `clientes/servidor-simulado.test.ts` y
// `clientes/servidor-paga.test.ts`.
import type {
  Cliente,
  DatosVenta,
  Producto,
  VentaAnulada,
  VentaDetalle,
  VentasDelDia,
} from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';
import { MENSAJE_CLIENTE } from './clientes';
import type { Anotada } from './stock';

/** valores.md, «Errores nuevos». */
export const MENSAJE_VENTA = {
  ventaInvalida: 'Esta venta está vacía, es muy grande o quedaría en S/ 0.00.',
  ventaYaGuardada: 'Esta venta ya se había guardado con otros datos. Vale la primera.',
  // 009
  ventaNoExiste: 'Esa venta no está en tus cuentas.',
  ventaYaAnulada:
    'Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.',
};

const NO_SE_ENTIENDE = 'La app envió algo que el servidor no entiende. Actualiza la app.';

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
  restar: (id: string, cantidad: number, venta: string) => Anotada;
  /** Devuelve lo de esa fila; `null` si el producto ya se cuenta de otra forma (009). */
  devolver: (fila: string) => Anotada | null;
  /** Alguien lo contó entre esas dos versiones (009). */
  seConto: (id: string, despuesDe: number, antesDe?: number) => boolean;
  buscarCliente: (id: string) => Cliente | undefined;
  /** Le suma ese fiado a su cuenta (010). */
  fiar: (cliente: string, venta: { id: string; total: number; hora: number }) => void;
  /** Devuelve el fiado de esa venta (011). */
  devolverFiado: (venta: string) => void;
};

/** Los campos de su medio, ni uno más (010: el fiado lleva a quién, y nada de con cuánto paga). */
const CAMPOS_DE_PAGO: Record<DatosVenta['pago']['medio'], string[]> = {
  efectivo: ['medio', 'paga_con'],
  yape_plin: ['medio'],
  tarjeta: ['medio'],
  fiado: ['cliente_id', 'medio'],
};
const pagoSeEntiende = (pago: DatosVenta['pago']) =>
  (CAMPOS_DE_PAGO as Record<string, string[] | undefined>)[pago.medio]?.join() ===
  Object.keys(pago).sort().join();
const aQuienSeFia = (pago: DatosVenta['pago']) =>
  pago.medio === 'fiado' ? pago.cliente_id : null;

/** Una fila de `anulaciones` (009). */
export type AnulacionDelServidor = {
  venta: string;
  /** Quién y desde qué celular. */
  quien: string;
  en: number;
  horaCelular: number;
};

// ---------------------------------------------------------------- los días de Lima (009)

/** «2026-12-22» para cualquier instante de ese día en Lima. */
export const diaEnLima = (instante: number) =>
  new Date(instante - 5 * 3_600_000).toISOString().slice(0, 10);

/** Cuatro, dos y dos cifras de un día que existe, del año 1970 al 9999. */
function existeElDia(dia: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(dia) || dia < '1970') return false;
  const fecha = new Date(`${dia}T00:00:00Z`);
  return !Number.isNaN(fecha.getTime()) && fecha.toISOString().startsWith(dia);
}

const DE_PAGINA = 50;

const fallo = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});

/** Lo que se compara al repetir una venta: todo menos `reloj`. El modo también (008). */
function comparable({ lineas, pago, total, hora }: DatosVenta): string {
  return JSON.stringify([
    lineas.map((l) => Object.entries(l).sort(([a], [b]) => (a < b ? -1 : 1))),
    [pago.medio, pago.medio === 'efectivo' ? pago.paga_con : aQuienSeFia(pago)],
    total,
    hora,
  ]);
}

const productoDe = (l: LineaQueLlega) => (l.modo === 'otro' ? null : l.producto_id);
const formaDe = (l: LineaQueLlega): Producto['se_vende_por'] =>
  l.modo === 'unidad' ? 'unidad' : 'kilo';

export function libroDeVentas({
  buscar,
  restar,
  devolver,
  seConto,
  buscarCliente,
  fiar,
  devolverFiado,
}: Almacen) {
  const guardadas = new Map<string, VentaDelServidor>();
  const anulaciones = new Map<string, AnulacionDelServidor>();
  /** Lo que movió cada línea al vender y lo que volvió al anular; `null` si no movió. */
  const vendido = new Map<string, (Anotada | null)[]>();
  const devuelto = new Map<string, (Anotada | null)[]>();

  /** «Qué vuelve»: antes de anular, lo que pasaría; después, lo que pasó. */
  function alAnular({ id, lineas }: VentaDelServidor, i: number) {
    const { modo, producto_id } = lineas[i]!;
    const salio = vendido.get(id)![i];
    const volvio = devuelto.get(id)?.[i];
    const vuelve = anulaciones.has(id)
      ? volvio
      : salio && buscar(producto_id!)!.se_vende_por === (modo === 'unidad' ? 'unidad' : 'kilo');
    if (!salio || !vuelve) return 'no_vuelve';
    return seConto(producto_id!, salio.version, volvio?.version) ? 'vuelve_y_se_conto' : 'vuelve';
  }

  function detalle(venta: VentaDelServidor): VentaDetalle {
    const { id, datos, total, redondeo, hora, lineas } = venta;
    return {
      id,
      hora,
      lineas: lineas.map(({ modo, nombre, cantidad, precio, importe }, i) => {
        if (modo === 'otro') return { modo, importe };
        const comun = { nombre, precio: precio!, importe, al_anular: alAnular(venta, i) } as const;
        return modo === 'unidad'
          ? { modo, cantidad: cantidad!, ...comun }
          : { modo, gramos: cantidad!, ...comun };
      }),
      pago: datos.pago,
      monto_exacto: total + redondeo,
      redondeo,
      total,
      anulada: anulaciones.get(id)?.en ?? null,
    };
  }

  const noExiste = () => fallo(404, 'venta_no_existe', MENSAJE_VENTA.ventaNoExiste);
  const noSeEntiende = () => fallo(400, 'pedido_invalido', NO_SE_ENTIENDE);

  return {
    ventas: () => [...guardadas.values()],
    anulaciones: () => [...anulaciones.values()],

    ver(id: string): Respuesta {
      const venta = guardadas.get(id);
      return venta ? { status: 200, cuerpo: detalle(venta) } : noExiste();
    },

    listar(consulta: URLSearchParams): Respuesta {
      const hoy = diaEnLima(Date.now());
      const dia = consulta.get('dia') ?? hoy;
      const despuesDe = consulta.get('despues_de');
      if (!existeElDia(dia) || (despuesDe !== null && !/^[0-9a-f-]{36}$/i.test(despuesDe))) {
        return noSeEntiende();
      }
      const ultima = despuesDe === null ? null : guardadas.get(despuesDe);
      if (ultima === undefined) return noExiste();
      type Puesto = Pick<VentaDelServidor, 'hora' | 'id'>;
      const antes = (a: Puesto, b: Puesto) =>
        b.hora - a.hora || Number(a.id < b.id) - Number(a.id > b.id);
      const todas = [...guardadas.values()];
      const suyas = todas.filter((v) => diaEnLima(v.hora) === dia).sort(antes);
      const faltan = suyas.filter((v) => !ultima || antes(ultima, v) < 0);
      const dias = [...new Set(todas.map((v) => diaEnLima(v.hora)))].sort();
      const valen = suyas.filter((v) => !anulaciones.has(v.id));
      const no = suyas.filter((v) => anulaciones.has(v.id));
      const suman = (ventas: VentaDelServidor[]) => ventas.reduce((s, v) => s + v.total, 0);
      const cuerpo: VentasDelDia = {
        dia,
        hoy,
        anterior: dias.findLast((d) => d < dia) ?? null,
        siguiente: dias.find((d) => d > dia) ?? (dia < hoy ? hoy : null),
        suma: {
          ventas: valen.length,
          vendido: suman(valen),
          anuladas: no.length,
          anulado: suman(no),
        },
        ventas: faltan.slice(0, DE_PAGINA).map(({ id, hora, lineas, datos, total }) => ({
          id,
          hora,
          primero: lineas[0]!.nombre,
          lineas: lineas.length,
          medio: datos.pago.medio,
          total,
          anulada: anulaciones.has(id),
        })),
        hay_mas: faltan.length > DE_PAGINA,
      };
      return { status: 200, cuerpo };
    },

    /** `quien`: la persona y su celular. */
    anular(id: string, { hora }: { hora: number }, quien: string): Respuesta {
      const venta = guardadas.get(id);
      if (!venta) return noExiste();
      const fiadoA = aQuienSeFia(venta.datos.pago);
      const anterior = anulaciones.get(id);
      if (anterior && anterior.quien !== quien) {
        return fallo(409, 'venta_ya_anulada', MENSAJE_VENTA.ventaYaAnulada);
      }
      if (!anterior) {
        anulaciones.set(id, { venta: id, quien, en: Date.now(), horaCelular: hora });
        devuelto.set(
          id,
          vendido.get(id)!.map((salio) => salio && devolver(salio.fila)),
        );
        if (fiadoA !== null) devolverFiado(id);
      }
      const suyos = venta.lineas.map((l) => l.producto_id).filter((p) => p !== null);
      const cuerpo: VentaAnulada = {
        venta: detalle(venta),
        productos: [...new Set(suyos)].map((p) => buscar(p)!),
        // Como está ahora; en otro medio no va.
        ...(fiadoA === null ? {} : { cliente: buscarCliente(fiadoA)! }),
      };
      return { status: anterior ? 200 : 201, cuerpo };
    },

    vender(id: string, datos: DatosVenta): Respuesta {
      const { lineas, pago } = datos;
      if (!lineas.every(seEntiende) || !pagoSeEntiende(pago)) return noSeEntiende();
      if (!lineas.every(cabe)) return fallo(422, 'venta_invalida', MENSAJE_VENTA.ventaInvalida);
      const cuentas = lineas.map(calcular);
      const exacto = cuentas.reduce((suma, { importe }) => suma + importe, 0);
      const redondeo = pago.medio === 'efectivo' ? exacto % 10 : 0;
      const total = exacto - redondeo;
      if (lineas.length < 1 || lineas.length > 200 || total < 1 || exacto > MONTO_MAXIMO) {
        return fallo(422, 'venta_invalida', MENSAJE_VENTA.ventaInvalida);
      }
      const fiadoA = aQuienSeFia(pago);
      const responder = (status: number, vale: number): Respuesta => ({
        status,
        cuerpo: {
          id,
          total: vale,
          // Una vez cada uno, en el orden de las líneas y como están ahora.
          productos: [...new Set(lineas.map(productoDe).filter((p) => p !== null))].map((p) =>
            buscar(p),
          ),
          // Como está ahora; en otro medio no va.
          ...(fiadoA === null ? {} : { cliente: buscarCliente(fiadoA) }),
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
      if (fiadoA !== null && !buscarCliente(fiadoA)) {
        return fallo(404, 'cliente_no_existe', MENSAJE_CLIENTE.clienteNoExiste);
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
      vendido.set(
        id,
        guardar.map((l) => (l.movio ? restar(l.producto_id!, l.cantidad!, id) : null)),
      );
      // El total que vale es el del servidor, aunque el celular dijera otro.
      if (fiadoA !== null) fiar(fiadoA, { id, total, hora });
      return responder(201, total);
    },
  };
}
