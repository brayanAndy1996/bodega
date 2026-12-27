// Lo que el servidor simulado de `apoyo.ts` sabe de stock y costo (spec 005,
// contrato/valores.md: «Sin contar», «Costo», «Al guardar un producto», «Al recibir» y «Al
// corregir»), con lo que cambió la 006 al recibir y lo que vuelve al anular (009). No es una prueba
// y no importa nada de la app: redondea y limpia por su cuenta.
import type {
  DatosCorreccion,
  DatosLlegadaDueno,
  DatosProducto,
  Producto,
} from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';

/** valores.md, «Errores nuevos». */
export const MENSAJE_STOCK = {
  soloDueno: 'Eso solo lo puede ver el dueño.',
  cantidadInvalida: 'Esa cantidad no sirve o es muy grande. Revísala.',
  costoInvalido:
    'Lo que pagaste va de S/ 0.01 a S/ 99999.99. Si no lo sabes, déjalo vacío.',
  proveedorInvalido:
    'Escribe el proveedor con letras o números, 60 como máximo, o déjalo vacío.',
  stockCambiado:
    'El stock cambió mientras contabas. Revisa tu cuenta y guarda otra vez.',
  formaCambiada:
    'Este producto ahora se vende de otra forma. Escribe la cantidad otra vez.',
  yaGuardado:
    'Esto ya se había guardado antes de que lo cambiaras. Si está mal, toca «Corregir».',
};

const CHOQUES = {
  stock_cambiado: MENSAJE_STOCK.stockCambiado,
  forma_cambiada: MENSAJE_STOCK.formaCambiada,
  ya_guardado: MENSAJE_STOCK.yaGuardado,
};

type Forma = Producto['se_vende_por'];

/** Lo pagado y lo que llegó, sin dividir: `Costo` del contrato. */
export type CostoGuardado = { pagado: number; cantidad: number };

/** Una fila del libro. `motivo: null` en una corrección es el primer conteo. */
export type Movimiento = { id: string; productoId: string; forma: Forma; cantidad: number } & (
  | {
      tipo: 'llegada';
      delDueno: boolean;
      pagado: number | null;
      proveedor: string | null;
      /** 017: la fecha que se escribió. */
      vence: string | null;
    }
  | { tipo: 'correccion'; motivo: string | null }
  | { tipo: 'venta'; venta: string }
  /** `anula`: la fila de la venta que devuelve. */
  | { tipo: 'anulacion'; venta: string; anula: string }
);

/** Una fila del libro y la `version` que tomó el producto con ella. */
export type Anotada = { fila: string; version: number };

export type Compra = {
  id: string;
  productoId: string;
  cantidad: number;
  pagado: number | null;
  proveedor: string | null;
};

export const unoDe = (forma: Forma) => (forma === 'kilo' ? 1000 : 1);

/** El costo que se muestra: el de 1 unidad o 1 000 g, al céntimo y la mitad sube. */
export function costoMostrado(costo: CostoGuardado, forma: Forma): number {
  const llego = BigInt(costo.cantidad);
  return Number((BigInt(unoDe(forma)) * BigInt(costo.pagado) * 2n + llego) / (2n * llego));
}

/** El proveedor se limpia como el nombre de un producto; `undefined` si no sirve. */
function limpiarProveedor(texto: string): string | undefined {
  const limpio = texto
    .replace(/\p{Cf}/gu, '')
    .replace(/[\u115f\u1160\u3164\uffa0]/g, ' ')
    .replace(/[\t\n\r]/g, ' ')
    .trim()
    .replace(/\s+/g, ' ');
  const largo = [...limpio].length;
  if (largo > 60 || /\p{Cc}/u.test(limpio) || !/[\p{L}\p{N}]/u.test(limpio)) return undefined;
  return limpio;
}

type Productos = {
  buscar: (id: string) => Producto | undefined;
  /** Guarda el producto y le pone la `version` siguiente. */
  poner: (producto: Producto) => Producto;
};

export function libroDeStock({ buscar, poner }: Productos) {
  const libro = new Map<string, Movimiento>();
  const costos = new Map<string, (CostoGuardado & { forma: Forma })[]>();
  const compras: Compra[] = [];
  /** Cuándo lo contó o corrigió una persona: ni `al_recibir` ni `cambio_de_forma`. */
  const conteos: { productoId: string; version: number }[] = [];
  let sinId = 0;

  /** La última fila de `costos` contada como hoy se vende el producto. */
  const vigente = (id: string, forma: Forma): CostoGuardado | null => {
    const fila = costos.get(id)?.findLast((c) => c.forma === forma);
    return fila ? { pagado: fila.pagado, cantidad: fila.cantidad } : null;
  };

  const anotarCosto = (id: string, costo: CostoGuardado, forma: Forma) =>
    void costos.set(id, [...(costos.get(id) ?? []), { ...costo, forma }]);

  const choqueDeStock = (codigo: keyof typeof CHOQUES, producto: Producto): Respuesta => ({
    status: 409,
    cuerpo: { codigo, mensaje: CHOQUES[codigo], producto },
  });
  const fallo = (status: number, codigo: string, mensaje: string): Respuesta => ({
    status,
    cuerpo: { codigo, mensaje },
  });
  const noExiste = () =>
    fallo(404, 'producto_no_existe', 'Ese producto ya no está en tu bodega.');

  /** Las cantidades del libro: lo que cambió el stock. */
  const anotar = (fila: Movimiento) => void libro.set(fila.id, fila);

  return {
    movimientos: (productoId?: string) =>
      [...libro.values()].filter((m) => !productoId || m.productoId === productoId),
    compras,
    vigente,
    anotarCosto,

    /** Lo que se puso al crear: `null` si se creó sin `stock`. */
    stockAlCrear(id: string): number | null {
      const fila = libro.get(id);
      return fila?.tipo === 'correccion' && fila.motivo === 'al_crear' ? fila.cantidad : null;
    },

    crear(producto: Producto, stock: DatosProducto['stock']): Producto {
      if (stock != null) {
        anotar({
          id: producto.id,
          productoId: producto.id,
          forma: producto.se_vende_por,
          cantidad: stock,
          tipo: 'correccion',
          motivo: 'al_crear',
        });
      }
      return { ...producto, stock: stock ?? 0, contado: stock != null };
    },

    /** Pasar de unidad a kilo, o al revés: queda en 0 y sin contar. */
    cambiarForma(antes: Producto, forma: Forma): Pick<Producto, 'stock' | 'contado'> {
      if (antes.se_vende_por === forma) return { stock: antes.stock, contado: antes.contado };
      if (antes.contado || antes.stock !== 0) {
        anotar({
          id: `forma-${(sinId += 1)}`,
          productoId: antes.id,
          forma,
          cantidad: -antes.stock,
          tipo: 'correccion',
          motivo: 'cambio_de_forma',
        });
      }
      return { stock: 0, contado: false };
    },

    /** Una línea de una venta (006). No cambia `contado` ni `edicion`. */
    vender(productoId: string, cantidad: number, venta: string): Anotada {
      const actual = buscar(productoId)!;
      const fila = `venta-${(sinId += 1)}`;
      const forma = actual.se_vende_por;
      anotar({ id: fila, productoId, forma, cantidad: -cantidad, tipo: 'venta', venta });
      const { version } = poner({ ...actual, stock: actual.stock - cantidad });
      return { fila, version };
    },

    /**
     * Devuelve lo que movió esa fila de una venta (009), o `null` si hoy se cuenta de otra forma. No
     * cambia `contado`.
     */
    devolver(vendida: string): Anotada | null {
      const suya = libro.get(vendida);
      if (suya?.tipo !== 'venta') throw new Error(`«${vendida}» no es una fila de venta`);
      const { productoId, forma, cantidad, venta } = suya;
      const actual = buscar(productoId)!;
      if (actual.se_vende_por !== forma) return null;
      const fila = `anulacion-${(sinId += 1)}`;
      anotar({
        id: fila,
        productoId,
        forma,
        cantidad: -cantidad,
        tipo: 'anulacion',
        venta,
        anula: vendida,
      });
      const { version } = poner({ ...actual, stock: actual.stock - cantidad });
      return { fila, version };
    },

    /** Alguien contó o corrigió ese producto entre esas dos versiones (009). */
    seConto: (productoId: string, despuesDe: number, antesDe = Infinity) =>
      conteos.some(
        (c) => c.productoId === productoId && c.version > despuesDe && c.version < antesDe,
      ),

    recibir(id: string, datos: DatosLlegadaDueno, delDueno: boolean): Respuesta {
      const { llegada } = datos;
      const pagado = datos.pagado ?? null;
      let proveedor: string | null = null;
      if (datos.proveedor != null) {
        const limpio = limpiarProveedor(datos.proveedor);
        if (limpio === undefined) {
          return fallo(422, 'proveedor_invalido', MENSAJE_STOCK.proveedorInvalido);
        }
        proveedor = limpio;
      }
      const actual = buscar(llegada.producto_id);
      const anterior = libro.get(id);
      if (anterior) {
        const ahora = actual ?? buscar(anterior.productoId)!;
        const igual =
          anterior.tipo === 'llegada' &&
          anterior.productoId === llegada.producto_id &&
          anterior.forma === llegada.se_vende_por &&
          anterior.cantidad === llegada.cantidad &&
          anterior.delDueno === delDueno &&
          anterior.pagado === pagado &&
          anterior.proveedor === proveedor &&
          anterior.vence === (llegada.vence ?? null) &&
          (llegada.precio == null || llegada.precio === ahora.precio);
        return igual ? { status: 200, cuerpo: ahora } : choqueDeStock('ya_guardado', ahora);
      }
      if (!actual) return noExiste();
      if (actual.se_vende_por !== llegada.se_vende_por) {
        return choqueDeStock('forma_cambiada', actual);
      }
      // 006, «Al recibir»: sin contar y bajo cero, primero vuelve a 0.
      const partirDeCero = !actual.contado && actual.stock < 0;
      if (partirDeCero) {
        anotar({
          id: `al-recibir-${(sinId += 1)}`,
          productoId: actual.id,
          forma: actual.se_vende_por,
          cantidad: -actual.stock,
          tipo: 'correccion',
          motivo: 'al_recibir',
        });
      }
      const precio = llegada.precio ?? actual.precio;
      // 017, «Al recibir»: mirando lo que había antes de sumar.
      const nueva = llegada.vence ?? null;
      const seAcabo = actual.contado && actual.stock <= 0;
      const queda = seAcabo ? nueva : ([actual.vence, nueva].filter(Boolean).sort()[0] ?? null);
      const cambia = precio !== actual.precio || queda !== (actual.vence ?? null);
      const sinFecha: Producto = { ...actual };
      delete sinFecha.vence;
      const quedo = poner({
        ...sinFecha,
        ...(queda ? { vence: queda } : {}),
        precio,
        stock: (partirDeCero ? 0 : actual.stock) + llegada.cantidad,
        contado: true,
        edicion: actual.edicion + (cambia ? 1 : 0),
      });
      const comun = { id, productoId: actual.id, cantidad: llegada.cantidad };
      anotar({ ...comun, forma: actual.se_vende_por, tipo: 'llegada', delDueno, pagado, proveedor, vence: nueva });
      if (delDueno) compras.push({ ...comun, pagado, proveedor });
      if (pagado !== null) {
        anotarCosto(actual.id, { pagado, cantidad: llegada.cantidad }, actual.se_vende_por);
      }
      return { status: 201, cuerpo: quedo };
    },

    corregir(id: string, datos: DatosCorreccion): Respuesta {
      const motivo = datos.motivo ?? null;
      const diferencia = datos.hay - datos.habia;
      const actual = buscar(datos.producto_id);
      const anterior = libro.get(id);
      if (anterior) {
        const ahora = actual ?? buscar(anterior.productoId)!;
        const igual =
          anterior.tipo === 'correccion' &&
          anterior.productoId === datos.producto_id &&
          anterior.forma === datos.se_vende_por &&
          anterior.motivo === motivo &&
          anterior.cantidad === diferencia;
        return igual ? { status: 200, cuerpo: ahora } : choqueDeStock('ya_guardado', ahora);
      }
      if (!actual) return noExiste();
      if (actual.se_vende_por !== datos.se_vende_por) {
        return choqueDeStock('forma_cambiada', actual);
      }
      if (actual.stock !== datos.habia || (motivo === null && actual.contado)) {
        return choqueDeStock('stock_cambiado', actual);
      }
      anotar({
        id,
        productoId: actual.id,
        forma: actual.se_vende_por,
        cantidad: diferencia,
        tipo: 'correccion',
        motivo,
      });
      const quedo = poner({ ...actual, stock: datos.hay, contado: true });
      conteos.push({ productoId: quedo.id, version: quedo.version });
      return { status: 201, cuerpo: quedo };
    },
  };
}
