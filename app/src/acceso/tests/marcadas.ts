// Lo que el servidor simulado de `apoyo.ts` sabe de las ventas marcadas (spec 014, contrato/valores.md,
// «Las marcadas»). No es una prueba y no importa nada de la app.
//
// Las marcadas se ponen a mano, con su motivo: `servidor.marcadas = [unaMarcada(1, …)]`, y desde ahí las
// dos rutas contestan con sus reglas. Las marcas que `ventas.ts` calcula no salen solas: así las pruebas
// de antes siguen sin avisos. `servidor.esVendedor`: las dos rutas dan 403.
import type { VentaMarcada, VentasMarcadas } from '@mi-bodega/cliente';

import type { Respuesta } from './apoyo';
import { MENSAJE_STOCK } from './stock';
import { MENSAJE_VENTA } from './ventas';

/** Una marcada como la guarda la bodega: si es nueva lo dice la revisión, no ella. */
export type MarcadaDelServidor = Omit<VentaMarcada, 'nueva'> & {
  /** Crece con lo que llega: la mayor es la última. */
  version: number;
};

type Almacen = {
  lista: () => MarcadaDelServidor[];
  revisadasHasta: () => number;
  ponerRevisadas: (hasta: number) => void;
  porPagina: () => number;
  esVendedor: () => boolean;
};

const fallo = (status: number, codigo: string, mensaje: string): Respuesta => ({
  status,
  cuerpo: { codigo, mensaje },
});

export function libroDeMarcadas({
  lista,
  revisadasHasta,
  ponerRevisadas,
  porPagina,
  esVendedor,
}: Almacen) {
  const soloDueno = () => fallo(403, 'solo_dueno', MENSAJE_STOCK.soloDueno);
  const cuantasNuevas = () => lista().filter((m) => m.version > revisadasHasta()).length;
  const laMayor = () => Math.max(0, ...lista().map((m) => m.version));

  return {
    ver(despuesDe: string | null): Respuesta {
      if (esVendedor()) return soloDueno();
      const todas = [...lista()].sort((a, b) => b.version - a.version);
      const ultima = despuesDe === null ? null : todas.find((m) => m.venta.id === despuesDe);
      if (ultima === undefined) {
        return fallo(404, 'venta_no_existe', MENSAJE_VENTA.ventaNoExiste);
      }
      const faltan = todas.filter((m) => !ultima || m.version < ultima.version);
      const cuerpo: VentasMarcadas = {
        ventas: faltan.slice(0, porPagina()).map(({ venta, motivos, version }) => ({
          venta,
          motivos,
          nueva: version > revisadasHasta(),
        })),
        nuevas: cuantasNuevas(),
        hasta: laMayor(),
        hay_mas: faltan.length > porPagina(),
      };
      return { status: 200, cuerpo };
    },

    /** Ni vuelve atrás ni pasa de lo que hay. */
    revisar(hasta: number): Respuesta {
      if (esVendedor()) return soloDueno();
      ponerRevisadas(Math.max(revisadasHasta(), Math.min(hasta, laMayor())));
      return { status: 200, cuerpo: { nuevas: cuantasNuevas() } };
    },
  };
}
