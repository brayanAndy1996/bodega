// `expo-file-system` y `expo-sharing` para Jest (spec 018). No es una prueba. Se usa con
// `jest.mock`; aquí queda lo que la app guardó y lo que mandó al menú de compartir.

export const disco = {
  /** Dirección → contenido, como texto. */
  archivos: new Map<string, string>(),
  falla: null as null | 'crear' | 'escribir',
};

export const menu = {
  disponible: true,
  /** El menú no abre. */
  falla: false,
  abiertos: [] as { direccion: string; opciones: unknown; contenido: string | undefined }[],
};

export function prepararModulos() {
  disco.archivos.clear();
  disco.falla = null;
  menu.disponible = true;
  menu.falla = false;
  menu.abiertos = [];
}

const CACHE = 'file:///pasajeros/';

class File {
  uri: string;
  constructor(carpeta: { uri: string }, nombre: string) {
    this.uri = `${carpeta.uri}${nombre}`;
  }
  /** Como el de verdad: sin `overwrite`, no pisa uno que ya está. */
  create(opciones?: { overwrite?: boolean }) {
    if (disco.falla === 'crear') throw new Error('No space left on device');
    if (disco.archivos.has(this.uri) && !opciones?.overwrite) {
      throw new Error('El archivo ya existe');
    }
    disco.archivos.set(this.uri, '');
  }
  write(bytes: Uint8Array) {
    if (disco.falla === 'escribir') return Promise.reject(new Error('No space left on device'));
    if (!disco.archivos.has(this.uri)) return Promise.reject(new Error('El archivo no existe'));
    disco.archivos.set(this.uri, Buffer.from(bytes).toString('utf8'));
    return Promise.resolve();
  }
}

export const archivos = { __esModule: true, File, Paths: { cache: { uri: CACHE } } };

export const compartir = {
  __esModule: true,
  isAvailableAsync: () => Promise.resolve(menu.disponible),
  shareAsync: (direccion: string, opciones?: unknown) => {
    if (menu.falla) return Promise.reject(new Error('No se pudo abrir el menú'));
    menu.abiertos.push({ direccion, opciones, contenido: disco.archivos.get(direccion) });
    return Promise.resolve();
  },
};

export const ARCHIVO = `${CACHE}Etiquetas.pdf`;
