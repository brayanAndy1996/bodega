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
  verEntraron,
  verMarcadas,
} from './marcadas';
import { sesionDeVentas, suscribirVentas } from './ventas';

const estaSinInternet = () => verCatalogo().fallo?.estado === 'sin_conexion';

/**
 * Se piden al mostrar la pantalla y al volver a la app, una vez por minuto como máximo; al volver
 * la señal, enseguida si el último pedido falló; `refrescar`, siempre. La pantalla usa también
 * `useCatalogo`, que abre la sesión. `alEntrar`, en «Inicio»: también cuando termina de enviarse la cola
 * y entró alguna, sin esperar el minuto (spec 022).
 */
export function useMarcadas({ alEntrar = false } = {}) {
  const marcadas = useSyncExternalStore(suscribirMarcadas, verMarcadas);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  const entraron = useSyncExternalStore(suscribirMarcadas, verEntraron) && alEntrar;

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      mostrarMarcadas(alEntrar);
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') mostrarMarcadas(alEntrar);
      });
      return () => oyente.remove();
      // `entraron` va para que, si entró alguna, se mire otra vez.
    }, [sesion, alEntrar, entraron]),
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
