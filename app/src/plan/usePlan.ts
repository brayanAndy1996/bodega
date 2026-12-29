// El plan de la bodega, para las pantallas que lo usan (spec 022, plan.md, «Contratos»).
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useSyncExternalStore } from 'react';
import { AppState } from 'react-native';

import { suscribirCatalogo, verCatalogo } from '../productos/catalogo';
import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';
import { type MiPlan, mostrarPlan, refrescarPlan, suscribirPlan, verPlan } from './plan';

const estaEnSoloVer = () => verCatalogo().soloVer;
const estaSinInternet = () => verCatalogo().fallo?.estado === 'sin_conexion';

/**
 * Se pide al mostrar la pantalla y al volver a la app, una vez por minuto como máximo; enseguida, si
 * cambió «Solo ver» o si volvió la señal y el último pedido falló; `refrescar`, siempre. La pantalla
 * usa también `useCatalogo`, que abre la sesión.
 */
export function usePlan(): MiPlan & { refrescar: () => void } {
  const visto = useSyncExternalStore(suscribirPlan, verPlan);
  const sesion = useSyncExternalStore(suscribirVentas, sesionDeVentas);
  const soloVer = useSyncExternalStore(suscribirCatalogo, estaEnSoloVer);

  useFocusEffect(
    useCallback(() => {
      if (!sesion) return;
      mostrarPlan();
      const oyente = AppState.addEventListener('change', (estado) => {
        if (estado === 'active') mostrarPlan();
      });
      return () => oyente.remove();
      // `soloVer` va para que, si cambia, se mire otra vez.
    }, [sesion, soloVer]),
  );

  const sinInternet = useSyncExternalStore(suscribirCatalogo, estaSinInternet);
  const { estado } = visto;
  const faltaba = useRef(false);
  useFocusEffect(
    useCallback(() => {
      if (sinInternet) faltaba.current = true;
      // El primer pedido puede estar en camino todavía: se espera a saber si falló.
      if (sinInternet || !faltaba.current || estado === 'cargando') return;
      faltaba.current = false;
      if (estado === 'sin_conexion') refrescarPlan();
    }, [sinInternet, estado]),
  );

  return { ...visto, refrescar: refrescarPlan };
}
