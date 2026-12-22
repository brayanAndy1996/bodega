// Lo que la app guarda en el almacén seguro del celular (valores.md, «En el celular»).
import type { SesionAbierta } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { deleteItemAsync, getItemAsync, setItemAsync } from 'expo-secure-store';

const SESION = 'sesion';
const DISPOSITIVO = 'dispositivo';

/** `null` si no hay sesión o lo guardado no se puede leer. */
export async function leerSesion(): Promise<SesionAbierta | null> {
  try {
    const texto = await getItemAsync(SESION);
    if (!texto) return null;
    const sesion = JSON.parse(texto) as Partial<SesionAbierta>;
    return sesion.token && sesion.bodega?.nombre ? (sesion as SesionAbierta) : null;
  } catch {
    return null;
  }
}

export function guardarSesion({ token, bodega }: SesionAbierta): Promise<void> {
  return setItemAsync(SESION, JSON.stringify({ token, bodega }));
}

export function borrarSesion(): Promise<void> {
  return deleteItemAsync(SESION);
}

/** Identificador de este celular: se crea una vez y no se borra al salir. */
export async function leerDispositivo(): Promise<string> {
  const guardado = await getItemAsync(DISPOSITIVO);
  if (guardado) return guardado;
  const nuevo = randomUUID();
  await setItemAsync(DISPOSITIVO, nuevo);
  return nuevo;
}
