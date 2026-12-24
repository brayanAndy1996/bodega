// «Imprimir», igual en «Venta lista» y en «Venta» (spec 028; dibujos 08e y 26b).
import { BotonClaro } from '../acceso/Boton';
import { imprimir, useImpresiones } from './imprimir';
import type { VentaDePapel } from './papel';

export function BotonImprimir({
  id,
  venta,
  encima = false,
}: {
  id: string;
  /** Chico, con el dibujo encima. */
  encima?: boolean;
  /** El papel se arma al tocar. `null`: todavía no se sabe de qué bodega es. */
  venta: () => VentaDePapel | null;
}) {
  const ocupado = useImpresiones().some((una) => una.id === id && una.estado === 'imprimiendo');
  function tocar() {
    const papel = venta();
    if (papel) void imprimir(id, papel);
  }
  return (
    <BotonClaro
      texto={ocupado ? 'Imprimiendo…' : 'Imprimir'}
      icono="impresora"
      ocupado={ocupado}
      encima={encima}
      alTocar={tocar}
    />
  );
}
