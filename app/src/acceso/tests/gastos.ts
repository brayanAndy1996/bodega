// Lo que el servidor simulado de `apoyo.ts` sabe de gastos y compras (spec 016; contrato/valores.md,
// «Anotar», «Quitar» y «Ver un mes»; y de la 023, «Completar» y «Anular»). No es una prueba y no importa nada de la app. Aquí se suma como en
// el servidor; las cifras que las pruebas esperan van escritas a mano en cada prueba.
import type { Compra, DatosDeCompra, DatosGasto, Gasto, Producto } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';
import { diaEnLima } from './ventas';

/** `quitado`: queda guardado y no sale en ninguna ruta. El orden del arreglo es el de anotado. */
export type GastoDelServidor = Gasto & { quitado?: boolean };

/** contrato/valores.md, «Errores nuevos». */
export const MENSAJE_GASTO = {
  conceptoInvalido: 'Escribe en qué gastaste, con letras o números, 40 como máximo.',
  gastoInvalido: 'El monto va de S/ 0.01 a S/ 99999.99.',
  fechaInvalida: 'Elige un día de este mes o del mes pasado, hasta hoy.',
  gastoYaGuardado: 'Ese gasto ya se había anotado con otros datos. Míralo en tu lista.',
  gastoNoExiste: 'Ese gasto no está en tus cuentas.',
  compraNoExiste: 'Esa compra no está en tus cuentas.',
  compraAnulada: 'Esa compra ya está anulada.',
  compraYaCompletada:
    'Esa compra ya dice cuánto pagaste. Si está mal, anúlala y anótala otra vez.',
};

const mal = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});

const sinMarca = ({ id, concepto, monto, fecha }: GastoDelServidor): Gasto => ({
  id,
  concepto,
  monto,
  fecha,
});

/** Los meses vecinos con algo; si no hay adelante y `mes` es de antes de este, `siguiente` es este. */
function vecinos(meses: string[], mes: string, este: string) {
  const antes = meses.filter((m) => m < mes).sort();
  const despues = meses.filter((m) => m > mes).sort();
  return {
    anterior: antes.at(-1) ?? null,
    siguiente: despues[0] ?? (mes < este ? este : null),
  };
}

export function libroDeGastos(mundo: {
  gastos: () => GastoDelServidor[];
  poner: (gastos: GastoDelServidor[]) => void;
  compras: () => Compra[];
  ponerCompras: (compras: Compra[]) => void;
  anuladas: Map<string, { compra: Compra; resto: boolean }>;
  /** Resta del stock lo que llegó, si toca, y lo dice. */
  restar: (compra: Compra) => boolean;
  producto: (id: string) => Producto | undefined;
  porPagina: () => number;
}) {
  const este = () => diaEnLima(Date.now()).slice(0, 7);

  return {
    anotar(id: string, datos: DatosGasto): Respuesta {
      const concepto = datos.concepto.trim().replace(/\s+/g, ' ');
      const actual = mundo.gastos().find((g) => g.id === id);
      if (actual) {
        const igual =
          actual.concepto === concepto &&
          actual.monto === datos.monto &&
          actual.fecha === datos.fecha;
        return igual
          ? { status: 200, cuerpo: sinMarca(actual) }
          : mal(409, 'gasto_ya_guardado', MENSAJE_GASTO.gastoYaGuardado);
      }
      const hoy = diaEnLima(Date.now());
      const [anio, mes] = hoy.split('-').map(Number) as [number, number];
      const desde = new Date(Date.UTC(anio, mes - 2, 1)).toISOString().slice(0, 10);
      if (datos.fecha < desde || datos.fecha > hoy) {
        return mal(422, 'fecha_invalida', MENSAJE_GASTO.fechaInvalida);
      }
      const nuevo = { id, concepto, monto: datos.monto, fecha: datos.fecha };
      mundo.poner([...mundo.gastos(), nuevo]);
      return { status: 201, cuerpo: nuevo };
    },

    quitar(id: string): Respuesta {
      const actual = mundo.gastos().find((g) => g.id === id);
      if (!actual) return mal(404, 'gasto_no_existe', MENSAJE_GASTO.gastoNoExiste);
      mundo.poner(mundo.gastos().map((g) => (g.id === id ? { ...g, quitado: true } : g)));
      return { status: 200, cuerpo: sinMarca(actual) };
    },

    verGastos(consulta: URLSearchParams): Respuesta {
      const mes = consulta.get('mes') ?? este();
      // Del más nuevo al más antiguo: por fecha y luego por cuándo se anotó.
      const todos = [...mundo.gastos()].reverse().sort((a, b) => b.fecha.localeCompare(a.fecha));
      const vivos = todos.filter((g) => !g.quitado);
      const delMes = todos.filter((g) => g.fecha.startsWith(mes));
      const despuesDe = consulta.get('despues_de');
      let desde = 0;
      if (despuesDe) {
        const i = delMes.findIndex((g) => g.id === despuesDe);
        if (i < 0) return mal(404, 'gasto_no_existe', MENSAJE_GASTO.gastoNoExiste);
        desde = i + 1;
      }
      const faltan = delMes.slice(desde).filter((g) => !g.quitado);
      const suman = delMes.filter((g) => !g.quitado);
      return {
        status: 200,
        cuerpo: {
          mes,
          hoy: diaEnLima(Date.now()),
          ...vecinos(vivos.map((g) => g.fecha.slice(0, 7)), mes, este()),
          suma: { gastos: suman.length, gastado: suman.reduce((s, g) => s + g.monto, 0) },
          gastos: faltan.slice(0, mundo.porPagina()).map(sinMarca),
          hay_mas: faltan.length > mundo.porPagina(),
        },
      };
    },

    completar(id: string, { pagado, proveedor }: DatosDeCompra): Respuesta {
      if (mundo.anuladas.has(id)) return mal(409, 'compra_anulada', MENSAJE_GASTO.compraAnulada);
      const actual = mundo.compras().find((c) => c.id === id);
      if (!actual) return mal(404, 'compra_no_existe', MENSAJE_GASTO.compraNoExiste);
      if (actual.pagado != null) {
        const igual =
          actual.pagado === pagado && (proveedor == null || proveedor === actual.proveedor);
        return igual
          ? { status: 200, cuerpo: actual }
          : mal(409, 'compra_ya_completada', MENSAJE_GASTO.compraYaCompletada);
      }
      const completa = { ...actual, pagado, proveedor: proveedor ?? actual.proveedor };
      mundo.ponerCompras(mundo.compras().map((c) => (c.id === id ? completa : c)));
      return { status: 201, cuerpo: completa };
    },

    anular(id: string): Respuesta {
      const antes = mundo.anuladas.get(id);
      if (antes) {
        const producto = mundo.producto(antes.compra.producto_id);
        return { status: 200, cuerpo: { producto, resto: antes.resto } };
      }
      const compra = mundo.compras().find((c) => c.id === id);
      if (!compra) return mal(404, 'compra_no_existe', MENSAJE_GASTO.compraNoExiste);
      const resto = mundo.restar(compra);
      mundo.anuladas.set(id, { compra, resto });
      mundo.ponerCompras(mundo.compras().filter((c) => c.id !== id));
      return { status: 201, cuerpo: { producto: mundo.producto(compra.producto_id), resto } };
    },

    verCompras(consulta: URLSearchParams): Respuesta {
      const mes = consulta.get('mes') ?? este();
      const todas = [...mundo.compras()].sort((a, b) => b.dia.localeCompare(a.dia));
      const delMes = todas.filter((c) => c.dia.startsWith(mes));
      const despuesDe = consulta.get('despues_de');
      let desde = 0;
      if (despuesDe) {
        const i = delMes.findIndex((c) => c.id === despuesDe);
        if (i < 0) return mal(404, 'compra_no_existe', MENSAJE_GASTO.compraNoExiste);
        desde = i + 1;
      }
      return {
        status: 200,
        cuerpo: {
          mes,
          hoy: diaEnLima(Date.now()),
          ...vecinos(todas.map((c) => c.dia.slice(0, 7)), mes, este()),
          suma: {
            compras: delMes.length,
            pagado: delMes.reduce((s, c) => s + (c.pagado ?? 0), 0),
            sin_monto: delMes.filter((c) => c.pagado == null).length,
          },
          compras: delMes.slice(desde, desde + mundo.porPagina()),
          hay_mas: delMes.length - desde > mundo.porPagina(),
        },
      };
    },
  };
}
