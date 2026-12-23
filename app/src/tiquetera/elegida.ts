// La tiquetera elegida en este celular (spec 028; plan.md, «Se guarda»). Es del celular y no de la
// cuenta: salir no la borra.
import { deleteItemAsync, getItemAsync, setItemAsync } from 'expo-secure-store';
import { useEffect, useSyncExternalStore } from 'react';

import { crearFila } from '../productos/fila';
import { nativo } from './nativo';
import type { Ancho, Letras } from './papel';

export type Tiquetera = {
  direccion: string;
  nombre: string;
  ancho: Ancho;
  letras: Letras;
  /** «Imprimir siempre al cobrar». */
  siempre: boolean;
};

const CLAVE = 'tiquetera';

let elegida: Tiquetera | null = null;
let lectura: Promise<boolean> | null = null;
/** Leer y guardar van de a uno: una lectura lenta no pisa lo que se acaba de elegir. */
const enFila = crearFila();
const suscritos = new Set<() => void>();

function poner(tiquetera: Tiquetera | null) {
  elegida = tiquetera;
  suscritos.forEach((avisar) => avisar());
}

/** `null` si está rota o tiene otra forma. */
function entender(texto: string | null): Tiquetera | null {
  try {
    const { direccion, nombre, ancho, letras, siempre } = JSON.parse(
      texto ?? '{}',
    ) as Partial<Tiquetera>;
    const bien =
      typeof direccion === 'string' &&
      typeof nombre === 'string' &&
      (ancho === 32 || ancho === 48) &&
      (letras === 1 || letras === 2 || letras === 3) &&
      typeof siempre === 'boolean';
    return bien ? { direccion, nombre, ancho, letras, siempre } : null;
  } catch {
    return null;
  }
}

/** La elegida, después de leer lo guardado. `null` también sin el módulo. Nunca lanza. */
export async function leerTiquetera(): Promise<Tiquetera | null> {
  if (!nativo) return null;
  lectura ??= enFila(async () => poner(entender(await getItemAsync(CLAVE))));
  // Si el celular no pudo leerla, la próxima vez se intenta de nuevo.
  if (!(await lectura)) lectura = null;
  return elegida;
}

function suscribir(avisar: () => void) {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}
const ver = () => elegida;

/** `null` si no hay ninguna, mientras se lee, y sin el módulo. */
export function useTiquetera(): Tiquetera | null {
  useEffect(() => void leerTiquetera(), []);
  return useSyncExternalStore(suscribir, ver);
}

/** `null` la quita. Con `fallo` sigue la que estaba. */
export async function guardarTiquetera(tiquetera: Tiquetera | null): Promise<'listo' | 'fallo'> {
  const bien = await enFila(async () => {
    if (tiquetera) await setItemAsync(CLAVE, JSON.stringify(tiquetera));
    else await deleteItemAsync(CLAVE);
    poner(tiquetera);
  });
  return bien ? 'listo' : 'fallo';
}
