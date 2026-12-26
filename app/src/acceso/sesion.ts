// Lo que la app guarda en el almacén seguro del celular (valores.md, «En el celular»).
import type { SesionAbierta } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { deleteItemAsync, getItemAsync, setItemAsync } from 'expo-secure-store';

import { borrarCatalogo } from '../productos/catalogo';
import { olvidarImpresiones } from '../tiquetera/imprimir';
import { cerrarVentas, olvidarVentaActual } from '../ventas/ventas';

const SESION = 'sesion';
const DISPOSITIVO = 'dispositivo';
const PASES = 'pases';
const NUMEROS_CON_PASE = 5;

/**
 * `null` si no hay sesión o lo guardado no se puede leer. Sin sesión se borra el catálogo: la app
 * pudo morir a la mitad de «Salir».
 */
export async function leerSesion(): Promise<SesionAbierta | null> {
  try {
    const texto = await getItemAsync(SESION);
    if (!texto) {
      void borrarCatalogo();
      return null;
    }
    const sesion = JSON.parse(texto) as Partial<SesionAbierta>;
    return sesion.token && sesion.bodega?.nombre ? (sesion as SesionAbierta) : null;
  } catch {
    return null;
  }
}

/** Qué sesión hay guardada, frente a la de ese token. No poder leerla no es no tenerla. */
export async function sesionGuardada(
  token: string,
): Promise<'esa' | 'otra' | 'ninguna' | 'fallo'> {
  try {
    const texto = await getItemAsync(SESION);
    if (!texto) return 'ninguna';
    return (JSON.parse(texto) as Partial<SesionAbierta>).token === token ? 'esa' : 'otra';
  } catch {
    return 'fallo';
  }
}

/** Guarda la sesión y, si se puede, el pase de ese número. */
export async function guardarSesion({ token, bodega }: SesionAbierta, celular: string) {
  await setItemAsync(SESION, JSON.stringify({ token, bodega }));
  // Se puede entrar sin haber salido: nada de la bodega anterior se imprime en esta.
  olvidarImpresiones();
  const numero = ultimasNueve(celular);
  try {
    const otros = (await leerPases()).filter(([n]) => n !== numero);
    const pases = [[numero, token, bodega.id], ...otros].slice(0, NUMEROS_CON_PASE);
    await setItemAsync(PASES, JSON.stringify(pases));
  } catch {
    // Sin pase se entra igual.
  }
}

/** El token de la última sesión de ese número en este celular, si se puede leer. */
export async function leerPase(celular: string): Promise<string | undefined> {
  const numero = ultimasNueve(celular);
  return (await leerPases()).find(([n]) => n === numero)?.[1];
}

/**
 * De cada pase que dice su bodega, del más nuevo al más antiguo: con él se entregan las ventas de un
 * celular sin sesión. Nunca lanza.
 */
export async function pasesConBodega(): Promise<{ bodega: string; token: string }[]> {
  return (await leerPases()).flatMap(([, token, bodega]) => (bodega ? [{ bodega, token }] : []));
}

/** La app anterior guardaba los pases sin su bodega: el de la sesión que se cierra la recibe. */
async function ponerBodegaEnElPase(token: string) {
  try {
    const { token: guardado, bodega } = JSON.parse(
      (await getItemAsync(SESION)) ?? '{}',
    ) as Partial<SesionAbierta>;
    if (guardado !== token || !bodega?.id) return;
    const pases = await leerPases();
    if (!pases.some(([, suyo, suBodega]) => suyo === token && !suBodega)) return;
    const conBodega = pases.map((pase) => (pase[1] === token ? [pase[0], token, bodega.id] : pase));
    await setItemAsync(PASES, JSON.stringify(conBodega));
  } catch {
    // La sesión se cierra igual: lo que falte enviar saldrá al volver a entrar.
  }
}

const ultimasNueve = (celular: string) => celular.replace(/[^0-9]/g, '').slice(-9);

type Pase = [numero: string, token: string, bodega?: string];

/** Del más reciente al más antiguo. Los que dejó la app anterior no dicen su bodega. */
async function leerPases(): Promise<Pase[]> {
  try {
    const lista: unknown = JSON.parse((await getItemAsync(PASES)) ?? '[]');
    return Array.isArray(lista) ? lista.filter(esPase).map(entenderPase) : [];
  } catch {
    return [];
  }
}

const esPase = (v: unknown): v is [string, string, unknown?] =>
  Array.isArray(v) && typeof v[0] === 'string' && /^[0-9a-f]{64}$/.test(String(v[1]));

const entenderPase = ([numero, token, bodega]: [string, string, unknown?]): Pase =>
  typeof bodega === 'string' && bodega ? [numero, token, bodega] : [numero, token];

/**
 * Borra la sesión guardada solo si es la de ese token: una respuesta atrasada no toca una más
 * nueva. Con ella se van el catálogo, lo que esperaba para imprimirse y, si es la persona quien sale,
 * la venta a medias. Las ventas por enviar quedan, y su pase dice de qué bodega son. `fallo`: el
 * celular no pudo leerla o borrarla.
 */
export async function olvidarSesion(
  token: string,
  quien: 'persona' | 'servidor' = 'persona',
): Promise<'borrada' | 'ninguna' | 'otra' | 'fallo'> {
  try {
    // Antes de borrarla: después ya no se sabría.
    await ponerBodegaEnElPase(token);
    const cual = await sesionGuardada(token);
    if (cual !== 'esa') return cual;
    await deleteItemAsync(SESION);
    olvidarImpresiones();
    await borrarCatalogo();
    if (quien === 'persona') await olvidarVentaActual();
    cerrarVentas();
    return 'borrada';
  } catch {
    return 'fallo';
  }
}

/** Identificador de este celular: se crea una vez y no se borra al salir. */
export async function leerDispositivo(): Promise<string> {
  const guardado = await getItemAsync(DISPOSITIVO);
  if (guardado) return guardado;
  const nuevo = randomUUID();
  await setItemAsync(DISPOSITIVO, nuevo);
  return nuevo;
}
