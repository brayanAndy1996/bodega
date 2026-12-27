import { useEffect, useState } from 'react';

import { haySesion, leerSesion } from './sesion';

const CADA_MS = 30_000;

/**
 * Si hay una sesión guardada; `null` mientras se lee. Si el celular no lo puede leer, se prueba otra
 * vez cada 30 segundos.
 */
export function useHaySesion(): 'si' | 'no' | 'no_se_sabe' | null {
  const [hay, setHay] = useState<'si' | 'no' | 'no_se_sabe' | null>(null);
  const falta = hay === null || hay === 'no_se_sabe';

  useEffect(() => {
    if (!falta) return;
    let vigente = true;
    // `leerSesion` también borra el catálogo que haya quedado sin sesión.
    const leer = async () => {
      const ahora = (await leerSesion()) ? 'si' : await haySesion();
      if (vigente) setHay(ahora);
    };
    void leer();
    const reloj = setInterval(() => void leer(), CADA_MS);
    return () => {
      vigente = false;
      clearInterval(reloj);
    };
  }, [falta]);

  return hay;
}
