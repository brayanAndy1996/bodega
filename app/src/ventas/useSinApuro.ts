// «Sí, anular», en la pregunta de una venta (26) y en la de un pago (30).
import { useCallback, useEffect, useRef } from 'react';

const ESPERA_MS = 600;

/**
 * Lo mismo que `hacer`, pero no responde en los primeros instantes: el dedo puede venir de «Anular».
 * Cuenta desde que aparece quien lo usa, así que va en un componente que nace con la pregunta.
 */
export function useSinApuro(hacer: () => void): () => void {
  const lista = useRef(false);
  useEffect(() => {
    const reloj = setTimeout(() => {
      lista.current = true;
    }, ESPERA_MS);
    return () => clearTimeout(reloj);
  }, []);
  return useCallback(() => {
    if (lista.current) hacer();
  }, [hacer]);
}
