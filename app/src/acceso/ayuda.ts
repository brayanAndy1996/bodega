// A quién escribirle si no se puede entrar (spec 021). Sale solo de `/v1/ayuda`.
import { verAyuda } from '@mi-bodega/cliente';
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useState } from 'react';

import { direccionDelServidor } from '../conexion/direccion';

const CADA_MS = 5000;

export type Ayuda =
  | { estado: 'cargando' }
  | { estado: 'sin_internet' }
  /** `contacto`: 9 cifras, o `null` si no hay o no sirve. */
  | { estado: 'listo'; contacto: string | null };

const contactoDe = (whatsapp: string | null | undefined): string | null =>
  whatsapp && /^9[0-9]{8}$/.test(whatsapp) ? whatsapp : null;

/**
 * Se pide al mostrar la pantalla y, mientras no haya internet, cada 5 segundos. Lo que ya venía en
 * camino sirve aunque se haya pasado a otra pantalla.
 */
export function useAyuda(): Ayuda {
  const [ayuda, setAyuda] = useState<Ayuda>({ estado: 'cargando' });
  const enCamino = useRef(false);
  const lista = useRef(false);

  const pedir = useCallback(async () => {
    if (enCamino.current || lista.current) return;
    enCamino.current = true;
    const resultado = await verAyuda(direccionDelServidor());
    enCamino.current = false;
    if (resultado.estado === 'sin_conexion') return setAyuda({ estado: 'sin_internet' });
    lista.current = true;
    const contacto = resultado.estado === 'listo' ? contactoDe(resultado.datos.whatsapp) : null;
    setAyuda({ estado: 'listo', contacto });
  }, []);

  useFocusEffect(
    useCallback(() => {
      void pedir();
      const reloj = setInterval(() => void pedir(), CADA_MS);
      return () => clearInterval(reloj);
    }, [pedir]),
  );

  return ayuda;
}
