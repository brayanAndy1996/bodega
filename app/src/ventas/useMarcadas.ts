// Las ventas por revisar, para las pantallas que las usan (spec 014, plan.md, «Contratos»).
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { suscribirCatalogo, verCatalogo } from '../productos/catalogo';
import {
  mostrarMarcadas,
  refrescarMarcadas,
  revisarLasMarcadas,
  suscribirMarcadas,
  traerMasMarcadas,
  verMarcadas,
} from './marcadas';
import { sesionDeVentas, suscribirVentas } from './ventas';

const estaSinInternet = () => verCatalogo().fallo?.estado === 'sin_conexion';

/**
 * Se piden al mostrar la pantalla y al volver a la app, una vez por minuto como máximo; al volver
 * la señal, enseguida si el último pedido falló; `refrescar`, siempre. La pantalla usa también
 * `useCatalogo`, que abre la sesión.
 */
export function useMarcadas() {
  const marcadas = useSyncExternalStore(suscribirMarcadas, verMarcadas);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      mostrarMarcadas();
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') mostrarMarcadas();
      });
      return () => oyente.remove();
    }, [sesion]),
  );

  const sinInternet = useSyncExternalStore(suscribirCatalogo, estaSinInternet);
  const { estado } = marcadas;
  const faltaba = useRef(false);
  useFocusEffect(
    useCallback(() => {
      if (sinInternet) faltaba.current = true;
      // El primer pedido puede estar en camino todavía: se espera a saber si falló.
      if (sinInternet || !faltaba.current || estado === 'cargando') return;
      faltaba.current = false;
      if (estado === 'sin_conexion') refrescarMarcadas();
    }, [sinInternet, estado]),
  );

  return {
    ...marcadas,
    traerMas: traerMasMarcadas,
    refrescar: refrescarMarcadas,
    revisar: revisarLasMarcadas,
  };
}
