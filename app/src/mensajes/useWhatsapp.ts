import { useCallback, useEffect, useRef, useState } from 'react';

import { abrirWhatsapp } from './whatsapp';

/** Cuánto tarda en responder otra vez después de abrir: dos toques abren una sola vez. */
const ESPERA_MS = 1000;

/** `fallo`: el último intento no se abrió. `como`: con qué enlace; debe ser siempre la misma función. */
export function useWhatsapp(como = abrirWhatsapp): {
  abrir: (celular: string | null, texto: string) => void;
  fallo: boolean;
} {
  const [fallo, setFallo] = useState(false);
  const ocupado = useRef(false);
  const reloj = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(reloj.current), []);
  const abrir = useCallback((celular: string | null, texto: string) => {
    if (ocupado.current) return;
    ocupado.current = true;
    setFallo(false);
    void como(celular, texto).then((resultado) => {
      if (resultado === 'fallo') {
        ocupado.current = false;
        setFallo(true);
      } else {
        reloj.current = setTimeout(() => {
          ocupado.current = false;
        }, ESPERA_MS);
      }
    });
  }, [como]);
  return { abrir, fallo };
}
