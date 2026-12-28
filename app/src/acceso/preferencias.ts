// Lo que este celular prefiere (spec 018; contrato/valores.md, «En el celular»). Es del celular y no
// de la cuenta: salir no lo borra.
import type { TamanoEtiquetas } from '@mi-bodega/cliente';
import { getItemAsync, setItemAsync } from 'expo-secure-store';
import { useFocusEffect } from 'expo-router';
import { useCallback, useState } from 'react';

import { crearFila } from '../productos/fila';

export type Preferencias = { nombres: boolean; tamano: TamanoEtiquetas };

const CLAVE = 'preferencias';
const DE_SIEMPRE: Preferencias = { nombres: true, tamano: 'a4' };

/** Leer y guardar van de a uno: una lectura lenta no pisa lo que se acaba de elegir. */
const enFila = crearFila();

/** Lo que falta o no se entiende vale como al principio. */
function entender(texto: string | null): Preferencias {
  try {
    const { nombres, tamano } = JSON.parse(texto ?? '{}') as Partial<Preferencias>;
    return {
      nombres: typeof nombres === 'boolean' ? nombres : DE_SIEMPRE.nombres,
      tamano: tamano === 'carta' || tamano === 'etiquetera' ? tamano : DE_SIEMPRE.tamano,
    };
  } catch {
    return DE_SIEMPRE;
  }
}

async function leer(): Promise<Preferencias> {
  let leidas = DE_SIEMPRE;
  await enFila(async () => {
    leidas = entender(await getItemAsync(CLAVE));
  });
  return leidas;
}

/**
 * Las de ahora (`null` mientras se leen) y cómo cambiarlas. Se leen cada vez que la pantalla vuelve
 * a verse. Con `fallo` siguen las que estaban.
 */
export function usePreferencias() {
  const [preferencias, setPreferencias] = useState<Preferencias | null>(null);

  useFocusEffect(
    useCallback(() => {
      let vigente = true;
      void leer().then((leidas) => vigente && setPreferencias(leidas));
      return () => {
        vigente = false;
      };
    }, []),
  );

  const cambiar = useCallback(async (cambios: Partial<Preferencias>) => {
    let nuevas = DE_SIEMPRE;
    const bien = await enFila(async () => {
      nuevas = { ...entender(await getItemAsync(CLAVE)), ...cambios };
      await setItemAsync(CLAVE, JSON.stringify(nuevas));
    });
    if (bien) setPreferencias(nuevas);
    return bien ? ('listo' as const) : ('fallo' as const);
  }, []);

  return [preferencias, cambiar] as const;
}
