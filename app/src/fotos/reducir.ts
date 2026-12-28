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
  let limpiar: (queda?: string) => void = () => {};
  try {
    limpiar = anotarLoQueHay(archivos);
    const hecha = await prepararla(archivos, origen);
    if (vecesBorradas() !== alEmpezar) {
      limpiar();
      return { estado: 'no_se_abre' };
    }
    limpiar(hecha.estado === 'lista' ? hecha.uri : undefined);
    return hecha;
  } catch {
    limpiar();
    return { estado: 'sin_espacio' };
  } finally {
    if (typeof origen === 'string') quitarArchivo(archivos, origen);
  }
}

/** La que no se va a guardar: al elegir otra o al salir del formulario. Nunca lanza. */
export async function borrarElegida(uri: string): Promise<void> {
  const archivos = await cargarArchivos();
  if (archivos) quitarArchivo(archivos, uri);
}

/**
 * Devuelve cómo borrar lo que el achicador deje desde ahora, menos `queda`. Al fallar no dice qué
 * archivo empezó, y en su carpeta puede estar la que el formulario ya tenía.
 */
function anotarLoQueHay({ Directory, Paths }: Archivos) {
  const carpeta = new Directory(Paths.cache, DEL_ACHICADOR);
  const habia = new Set(loQueHay(carpeta).map((uno) => uno.name));
  return (queda?: string) => {
    try {
      for (const uno of loQueHay(carpeta)) {
        if (!habia.has(uno.name) && !queda?.endsWith(`/${uno.name}`)) quitar(uno);
      }
    } catch {
      // Se van con «Salir».
    }
  };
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
  { File }: Archivos,
  { SaveFormat }: Achicador,
  cuadrada: Imagen,
): Promise<Reducida> {
  for (const compress of CALIDADES) {
    const { uri } = await cuadrada.saveAsync({ compress, format: SaveFormat.JPEG });
    const jpeg = await new File(uri).bytes();
    // Sin espacio, Android la deja cortada y no avisa.
    if (jpeg.at(-2) !== 0xff || jpeg.at(-1) !== 0xd9) return { estado: 'sin_espacio' };
    if (jpeg.length <= PESO_MAXIMO) return { estado: 'lista', id: randomUUID(), uri };
  }
  return { estado: 'no_se_abre' };
}
