import type { Producto } from '@mi-bodega/cliente';
import { useEffect, useMemo, useState } from 'react';
import { AppState } from 'react-native';

import { hoyDelCelular } from '../gastos/textos';
import { losAvisos } from './avisos';

const CADA_MS = 60_000;

/** El día de Lima. Se mira cada minuto con la app a la vista, y al volver a ella. */
export function useHoy(): string {
  const [hoy, setHoy] = useState(hoyDelCelular);
  useEffect(() => {
    const mirar = () => setHoy(hoyDelCelular());
    let reloj = setInterval(mirar, CADA_MS);
    const oyente = AppState.addEventListener('change', (estado) => {
      clearInterval(reloj);
      if (estado !== 'active') return;
      reloj = setInterval(mirar, CADA_MS);
      mirar();
    });
    mirar();
    return () => {
      clearInterval(reloj);
      oyente.remove();
    };
  }, []);
  return hoy;
}

/** Recibe los de `useCatalogo`, que ya restan lo vendido por enviar. */
export function useAvisos(productos: Producto[]) {
  const hoy = useHoy();
  return useMemo(() => ({ ...losAvisos(productos, hoy), hoy }), [productos, hoy]);
}
