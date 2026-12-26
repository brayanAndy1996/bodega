// Las ventas por revisar, para las pantallas que las usan (spec 014, plan.md, «Contratos»).
import { useFocusEffect } from 'expo-router';
import { useCallback, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import {
  mostrarMarcadas,
  refrescarMarcadas,
  revisarLasMarcadas,
  suscribirMarcadas,
  traerMasMarcadas,
  verMarcadas,
} from './marcadas';
import { sesionDeVentas, suscribirVentas } from './ventas';

/**
 * Se piden al mostrar la pantalla y al volver a la app, una vez por minuto como máximo; `refrescar`,
 * siempre. La pantalla usa también `useCatalogo`, que abre la sesión.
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

  return {
    ...marcadas,
    traerMas: traerMasMarcadas,
    refrescar: refrescarMarcadas,
    revisar: revisarLasMarcadas,
  };
}
