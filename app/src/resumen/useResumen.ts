// El resumen, para las pantallas que lo usan (spec 015, plan.md, «Contratos»).
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { suscribirCatalogo, verCatalogo } from '../productos/catalogo';
import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';
import {
  mostrarResumen,
  refrescarResumen,
  suscribirResumen,
  verElResumen,
  volvioLaSenal,
} from './resumen';

const estaSinInternet = () => verCatalogo().fallo?.estado === 'sin_conexion';

/**
 * Se pide al mostrar la pantalla, al volver a la app y al volver la señal, una vez por minuto como
 * máximo; sin esperar, si algo cambió o el último falló por falta de señal; `refrescar`, siempre. La
 * pantalla usa también `useCatalogo`, que abre la sesión.
 */
export function useResumen() {
  const { cifras, estado, pidiendo, porPedir } = useSyncExternalStore(
    suscribirResumen,
    verElResumen,
  );
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      mostrarResumen();
      const oyente = AppState.addEventListener('change', (nuevo) => {
        if (nuevo === 'active') mostrarResumen();
      });
      return () => oyente.remove();
    }, [sesion]),
  );

  // Una venta que entra con la pantalla a la vista también cuenta.
  useFocusEffect(
    useCallback(() => {
      if (porPedir) mostrarResumen();
    }, [porPedir]),
  );

  const sinInternet = useSyncExternalStore(suscribirCatalogo, estaSinInternet);
  const faltaba = useRef(false);
  useFocusEffect(
    useCallback(() => {
      if (sinInternet) faltaba.current = true;
      // El pedido puede estar en camino todavía: se espera a saber si falló.
      if (sinInternet || !faltaba.current || pidiendo) return;
      faltaba.current = false;
      volvioLaSenal();
    }, [sinInternet, pidiendo]),
  );

  return { cifras, estado, refrescar: refrescarResumen };
}
