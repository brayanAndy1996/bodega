// De la foto tomada o elegida al JPEG que se envía (spec 019; contrato/valores.md, «Al elegirla»).
// `expo-image-manipulator` se carga al usarlo: una app instalada antes de la 019 no lo trae.
import type { PictureRef } from 'expo-camera';
import { randomUUID } from 'expo-crypto';

import {
  type Archivos,
  cargarArchivos,
  DEL_ACHICADOR,
  loQueHay,
  quitar,
  quitarArchivo,
  vecesBorradas,
} from './disco';

/** Lista para enviar: `id` es el que tendrá en el servidor, y no cambia al repetir el envío. */
export type FotoElegida = { id: string; uri: string };
type Falla = { estado: 'no_se_abre' | 'sin_espacio' | 'sin_modulo' };
export type Reducida = ({ estado: 'lista' } & FotoElegida) | Falla;

type Achicador = typeof import('expo-image-manipulator');
type Imagen = Awaited<
  ReturnType<ReturnType<Achicador['ImageManipulator']['manipulate']>['renderAsync']>
>;

const LADO = 600;
/** Al abrirla: entera, una de 108 megapíxeles no entra en la memoria. */
const LADO_AL_ABRIR = 1600;
const PESO_MAXIMO = 153_600;
const CALIDADES = [0.7, 0.5, 0.3];

/**
 * El cuadrado del centro, de 600 × 600. La copia que dejó el selector se borra siempre, y si algo
 * falla, o si la sesión se cierra mientras tanto, no queda nada. Nunca lanza.
 */
export async function reducir(origen: string | PictureRef): Promise<Reducida> {
  const archivos = await cargarArchivos();
  if (!archivos) return { estado: 'sin_modulo' };
  const alEmpezar = vecesBorradas();
  try {
    const hecha = await prepararla(archivos, origen);
    if (hecha.estado !== 'lista' || vecesBorradas() === alEmpezar) return hecha;
    descartar(archivos, hecha.uri);
    return { estado: 'no_se_abre' };
  } catch {
    return { estado: 'sin_espacio' };
  } finally {
    if (typeof origen === 'string') quitarArchivo(archivos, origen);
  }
}

/** La que no se va a guardar: al elegir otra o al salir del formulario. Nunca lanza. */
export async function borrarElegida(uri: string): Promise<void> {
  const archivos = await cargarArchivos();
  if (archivos) descartar(archivos, uri);
}

// Puede haber dos preparándose: quien vuelve a la mitad y toma otra. Ninguna espera a la otra, y
// ninguna borra lo de la otra.
/** Los nombres de lo que hizo el achicador y todavía es de alguien. */
const deAlguien = new Set<string>();
let escribiendo = 0;
/** Una escritura falló: quedó un archivo, y el achicador no dice cuál. */
let hayRestos = false;

const nombreDe = (uri: string) => uri.slice(uri.lastIndexOf('/') + 1);

function descartar(archivos: Archivos, uri: string) {
  deAlguien.delete(nombreDe(uri));
  quitarArchivo(archivos, uri);
}

async function escribir(
  archivos: Archivos,
  { SaveFormat }: Achicador,
  cuadrada: Imagen,
  compress: number,
): Promise<string> {
  olvidarLasQueNoEstan(archivos);
  escribiendo += 1;
  try {
    const { uri } = await cuadrada.saveAsync({ compress, format: SaveFormat.JPEG });
    deAlguien.add(nombreDe(uri));
    return uri;
  } catch (error) {
    hayRestos = true;
    throw error;
  } finally {
    escribiendo -= 1;
    // Con otra a medio escribir no se sabe cuál es el resto: lo borra la última que termine.
    if (hayRestos && escribiendo === 0) borrarRestos(archivos);
  }
}

const enSuCarpeta = ({ Directory, Paths }: Archivos) =>
  loQueHay(new Directory(Paths.cache, DEL_ACHICADOR));

/** Las que pasaron a las guardadas o se fueron con «Salir». */
function olvidarLasQueNoEstan(archivos: Archivos) {
  try {
    const hay = new Set(enSuCarpeta(archivos).map((uno) => uno.name));
    for (const nombre of deAlguien) if (!hay.has(nombre)) deAlguien.delete(nombre);
  } catch {
    // Recordar de más no borra nada.
  }
}

/** Lo que no es de nadie. */
function borrarRestos(archivos: Archivos) {
  hayRestos = false;
  try {
    for (const uno of enSuCarpeta(archivos)) {
      if (!deAlguien.has(uno.name)) quitar(uno);
    }
  } catch {
    // Se van con «Salir».
  }
}

async function prepararla(archivos: Archivos, origen: string | PictureRef): Promise<Reducida> {
  const achicador = await import('expo-image-manipulator').catch(() => null);
  if (!achicador) return { estado: 'sin_modulo' };
  const cuadrada = await recortar(achicador, origen).catch(() => null);
  if (!cuadrada) return { estado: 'no_se_abre' };
  try {
    return await guardarla(archivos, achicador, cuadrada);
  } finally {
    cuadrada.release();
  }
}

async function recortar({ ImageManipulator }: Achicador, origen: string | PictureRef) {
  const trabajo = ImageManipulator.manipulate(origen, {
    maxWidth: LADO_AL_ABRIR,
    maxHeight: LADO_AL_ABRIR,
  });
  try {
    const { width, height } = await trabajo.renderAsync();
    const lado = Math.min(width, height);
    return await trabajo
      .crop({
        originX: Math.floor((width - lado) / 2),
        originY: Math.floor((height - lado) / 2),
        width: lado,
        height: lado,
      })
      .resize({ width: LADO, height: LADO })
      .renderAsync();
  } finally {
    trabajo.release();
  }
}

/** Con la mejor calidad que entre en el tope. Lanza si no se puede escribir. */
async function guardarla(
  archivos: Archivos,
  achicador: Achicador,
  cuadrada: Imagen,
): Promise<Reducida> {
  for (const calidad of CALIDADES) {
    const uri = await escribir(archivos, achicador, cuadrada, calidad);
    let sirve = false;
    try {
      const jpeg = await new archivos.File(uri).bytes();
      // Sin espacio, Android la deja cortada y no avisa.
      if (jpeg.at(-2) !== 0xff || jpeg.at(-1) !== 0xd9) return { estado: 'sin_espacio' };
      sirve = jpeg.length <= PESO_MAXIMO;
      if (sirve) return { estado: 'lista', id: randomUUID(), uri };
    } finally {
      if (!sirve) descartar(archivos, uri);
    }
  }
  return { estado: 'no_se_abre' };
}
