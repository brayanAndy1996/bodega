// Las carpetas de archivos pasajeros donde hay fotos. `expo-file-system` se carga al usarlo, como en
// `etiquetas/compartir.ts`.

/** Las fotos guardadas, por bodega. */
export const GUARDADAS = 'fotos';
/** Donde el selector deja la copia de la elegida, y el achicador, lo que hace. */
const DEL_SELECTOR = 'ImagePicker';
export const DEL_ACHICADOR = 'ImageManipulator';

export type Archivos = typeof import('expo-file-system');

export const cargarArchivos = (): Promise<Archivos | null> =>
  import('expo-file-system').catch(() => null);

/** Lo quita, si está. Nunca lanza: lo que no se deja borrar se intenta otra vez al salir. */
export function quitar(que: InstanceType<Archivos['File' | 'Directory']>) {
  try {
    if (que.exists) que.delete();
  } catch {
    // Está en la carpeta de pasajeros: Android también la vacía.
  }
}

export function quitarArchivo({ File }: Archivos, uri: string) {
  try {
    quitar(new File(uri));
  } catch {
    // Una dirección que no es de un archivo.
  }
}

/** Lo que hay en esa carpeta; nada, si no existe. */
export const loQueHay = (carpeta: InstanceType<Archivos['Directory']>) =>
  carpeta.exists ? carpeta.list() : [];

let borradas = 0;
/** Cambia cada vez que se borra todo: lo que se estaba haciendo ya no es de nadie. */
export const vecesBorradas = () => borradas;

/** Las guardadas y los restos de preparar otra. Nunca lanza. */
export async function borrarTodas(): Promise<void> {
  const archivos = await cargarArchivos();
  if (!archivos) return;
  const { Directory, Paths } = archivos;
  for (const nombre of [GUARDADAS, DEL_SELECTOR, DEL_ACHICADOR]) {
    try {
      quitar(new Directory(Paths.cache, nombre));
    } catch {
      // Que una falle no deja a las otras.
    }
  }
  borradas += 1;
}
