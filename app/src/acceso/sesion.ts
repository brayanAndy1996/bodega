// Lo que la app guarda en el almacén seguro del celular (valores.md, «En el celular»).
import { salir, type SesionAbierta } from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import { deleteItemAsync, getItemAsync, setItemAsync } from 'expo-secure-store';

import { direccionDelServidor } from '../conexion/direccion';
import { borrarCatalogo } from '../productos/catalogo';
import { olvidarImpresiones } from '../tiquetera/imprimir';
import { bodegasPorEnviar, cerrarVentas, olvidarVentaActual } from '../ventas/ventas';

const SESION = 'sesion';
const DISPOSITIVO = 'dispositivo';
const PASES = 'pases';
const NUMEROS_CON_PASE = 5;
/** Con los de bodegas que tienen ventas por enviar. */
const PASES_COMO_MAXIMO = 10;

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
    return entenderSesion(texto);
  } catch {
    return null;
  }
}

function entenderSesion(texto: string): SesionAbierta | null {
  const sesion = JSON.parse(texto) as Partial<SesionAbierta>;
  return sesion.token && sesion.bodega?.nombre ? (sesion as SesionAbierta) : null;
}

/** Si hay una sesión que `leerSesion` pueda dar. No poder leerla no es no tenerla. */
export async function haySesion(): Promise<'si' | 'no' | 'no_se_sabe'> {
  try {
    const texto = await getItemAsync(SESION);
    return texto && entenderSesion(texto) ? 'si' : 'no';
  } catch {
    return 'no_se_sabe';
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

/** Cierra en el servidor solo esa sesión, sin esperar ni decir nada si falla: `salir` nunca lanza. */
export function descartarSesion(token: string): void {
  void salir(direccionDelServidor(), token);
}

/** El token de la sesión guardada, si se puede leer. */
async function tokenGuardado(): Promise<string | undefined> {
  try {
    return (JSON.parse((await getItemAsync(SESION)) ?? '{}') as Partial<SesionAbierta>).token;
  } catch {
    return undefined;
  }
}

/**
 * Guarda la sesión y, si se puede, el pase de ese número. Si alguien entra sin que el anterior saliera, la
 * de él se cierra. Si el celular no puede guardarla lanza, y se cierra la recién abierta.
 */
export async function guardarSesion({ token, bodega, rol }: SesionAbierta, celular: string) {
  const anterior = await tokenGuardado();
  // Con él saldrán sus ventas por enviar: después ya no se sabría.
  if (anterior && anterior !== token) await ponerBodegaEnElPase(anterior);
  try {
    await setItemAsync(SESION, JSON.stringify({ token, bodega, rol }));
  } catch (error) {
    descartarSesion(token);
    throw error;
  }
  if (anterior && anterior !== token) descartarSesion(anterior);
  // Se puede entrar sin haber salido: nada de la bodega anterior se imprime en esta.
  olvidarImpresiones();
  // Antes de leer los pases: así nadie los cambia entre leerlos y guardarlos.
  const conVentas = await bodegasPorEnviar();
  try {
    const habia = await leerPases();
    // Si no se pueden leer, escribir encima borraría los de las ventas por enviar.
    if (!habia) return;
    const pases = conElNuevo([ultimasNueve(celular), token, bodega.id], habia, conVentas);
    await setItemAsync(PASES, JSON.stringify(pases));
  } catch {
    // Sin pase se entra igual.
  }
}

/**
 * Los de los números más recientes, uno por número, y los de toda bodega con ventas por enviar: sin el
 * suyo no saldrían hasta que alguien entre a ella. `conVentas` es `null` si no se pudo saber cuáles son.
 */
function conElNuevo(nuevo: Required<Pase>, habia: Pase[], conVentas: string[] | null): Pase[] {
  const [numero, , bodega] = nuevo;
  const numeros = new Set([numero]);
  const otros = habia.filter(([suNumero, , suya]) => {
    if (suNumero === numero && (!suya || suya === bodega)) return false;
    const reciente = suNumero !== SIN_NUMERO && !numeros.has(suNumero) && numeros.size < NUMEROS_CON_PASE;
    if (reciente) numeros.add(suNumero);
    return reciente || !conVentas || (suya !== undefined && conVentas.includes(suya));
  });
  return [nuevo, ...otros].slice(0, PASES_COMO_MAXIMO);
}

/** El token de la última sesión de ese número en este celular, si se puede leer. */
export async function leerPase(celular: string): Promise<string | undefined> {
  const numero = ultimasNueve(celular);
  if (numero === SIN_NUMERO) return undefined;
  return (await leerPases())?.find(([n]) => n === numero)?.[1];
}

/**
 * De cada pase que dice su bodega, del más nuevo al más antiguo: con él se entregan las ventas de un
 * celular sin sesión. Nunca lanza.
 */
export async function pasesConBodega(): Promise<{ bodega: string; token: string }[]> {
  return (await pasesParaEntregar()) ?? [];
}

/** Los mismos, o `null` si el celular no los pudo leer. */
export async function pasesParaEntregar(): Promise<{ bodega: string; token: string }[] | null> {
  const pases = await leerPases();
  return pases?.flatMap(([, token, bodega]) => (bodega ? [{ bodega, token }] : [])) ?? null;
}

/**
 * El pase de la sesión que se cierra dice su bodega: la app anterior los guardaba sin ella. Si ninguno
 * lleva su token, porque no se pudo guardar al entrar, se agrega: si no, lo vendido saldría con el de una
 * sesión anterior.
 */
async function ponerBodegaEnElPase(token: string) {
  try {
    const { token: guardado, bodega } = JSON.parse(
      (await getItemAsync(SESION)) ?? '{}',
    ) as Partial<SesionAbierta>;
    if (guardado !== token || !bodega?.id) return;
    const pases = await leerPases();
    if (!pases) return;
    const suyo = pases.find((pase) => pase[1] === token);
    if (suyo?.[2]) return;
    const conBodega = suyo
      ? pases.map((pase) => (pase[1] === token ? [pase[0], token, bodega.id] : pase))
      : [[SIN_NUMERO, token, bodega.id], ...pases].slice(0, PASES_COMO_MAXIMO);
    await setItemAsync(PASES, JSON.stringify(conBodega));
  } catch {
    // La sesión se cierra igual: lo que falte enviar saldrá al volver a entrar.
  }
}

/** El número sin el 51 ni separadores. */
export const ultimasNueve = (celular: string) => celular.replace(/[^0-9]/g, '').slice(-9);

/** El de un pase que se agregó al cerrarse la sesión: ya no se sabe con qué número entró. */
const SIN_NUMERO = '';
type Pase = [numero: string, token: string, bodega?: string];

/**
 * Del más reciente al más antiguo. Los que dejó la app anterior no dicen su bodega. `null`: el celular
 * no los pudo leer. Los que no se entienden no están.
 */
async function leerPases(): Promise<Pase[] | null> {
  let texto: string | null;
  try {
    texto = await getItemAsync(PASES);
  } catch {
    return null;
  }
  try {
    const lista: unknown = JSON.parse(texto ?? '[]');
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
