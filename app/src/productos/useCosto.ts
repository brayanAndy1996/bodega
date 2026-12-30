// El costo se pide al abrir cada pantalla y vive solo en ella (valores.md, «Catálogo guardado»).
import { type Costo, type Producto, verProductoDueno } from '@mi-bodega/cliente';
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useState } from 'react';

import { cerradaPorElServidor } from '../acceso/navegacion';
import { esDueno } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { sesionDeVentas } from '../ventas/ventas';

/** `undefined`: buscando. `par`: tal como llegó, y `null` si no se sabe. */
export type CostoVisto =
  | { forma: Producto['se_vende_por']; par: Costo | null }
  | 'fallo'
  | undefined;

/**
 * Lo que cuesta el producto `id`; con `null`, o si entró un vendedor, no se pide nada. Se pide otra vez cada vez que la
 * pantalla vuelve a verse, si cambia `cambio` y con `volverAPedir`. Con `conservar` se queda el
 * que ya llegó: es el que la persona vio al escribir encima.
 */
export function useCosto(
  id: string | null,
  token: string | undefined,
  cambio?: number,
  conservar = false,
) {
  const router = useRouter();
  const [visto, setVisto] = useState<{ id: string; costo: CostoVisto }>();
  const [vez, setVez] = useState(0);
  const basta = conservar && visto !== undefined;

  useFocusEffect(
    useCallback(() => {
      if (!id || !token || basta) return;
      const sesion = sesionDeVentas();
      // Las pantallas la abren con el catálogo; si ya no es esa, se está cerrando.
      if (sesion?.token !== token || !esDueno(sesion)) return;
      let vigente = true;
      void verProductoDueno(direccionDelServidor(), token, id).then(async (resultado) => {
        if (!vigente) return;
        if (resultado.estado === 'listo') {
          const { producto, costo: par = null } = resultado.datos;
          return setVisto({ id, costo: { forma: producto.se_vende_por, par } });
        }
        if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
          if ((await cerradaPorElServidor(router, token, resultado.mensaje)) === 'borrada') return;
        }
        setVisto({ id, costo: 'fallo' });
      });
      return () => {
        vigente = false;
      };
      // `cambio` y `vez` no se usan dentro: están para que se vuelva a pedir.
    }, [id, token, cambio, vez, basta, router]),
  );

  const volverAPedir = useCallback(() => {
    setVisto(undefined);
    setVez((v) => v + 1);
  }, []);

  return [visto?.id === id ? visto?.costo : undefined, volverAPedir] as const;
}
