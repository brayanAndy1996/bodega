// `expo-file-system`, `expo-image-picker` y `expo-image-manipulator` para Jest (spec 019). No es una
// prueba. Se usa con `jest.mock`; aquí queda lo que la app dejó en el celular y lo que pidió.
//
// De los tres solo está la forma nueva: `File`, `Directory` y `Paths`; `launchImageLibraryAsync`; e
// `ImageManipulator.manipulate`. `manipulateAsync` no está: no deja achicar al abrir.
//
// El estado va en `globalThis`: una app que se enciende otra vez carga estos módulos de nuevo, y el
// celular sigue siendo el mismo.

/** Un pedazo de la original, en sus puntos. */
type Recorte = { x: number; y: number; ancho: number; alto: number };
type Abierta = { n: number; width: number; height: number; de: Recorte; girada: number };

const inicial = () => ({
  /** Dirección → contenido. */
  disco: new Map<string, Uint8Array>(),
  carpetas: new Set<string>(),
  /** No se puede escribir nada más. */
  lleno: false,
  /** Lo que mide y qué número tiene cada imagen del celular. */
  imagenes: new Map<string, { n: number; width: number; height: number }>(),
  galeria: {
    /** Lo que la persona va a elegir; `null`: cierra sin elegir. */
    elige: { width: 4000, height: 3000 } as { width: number; height: number } | null,
    falla: false,
    elegidas: 0,
    opciones: [] as Record<string, unknown>[],
    /** Lo que no debe pedirse: permisos, o abrir otra cámara. */
    deMas: [] as string[],
  },
  achicador: {
    /**
     * `abrir`: no entiende la imagen. `guardar`: se acaba el espacio y falla. `a_medias`: se acaba y no
     * avisa, porque en Android `Bitmap.compress` no lanza: deja el archivo cortado.
     */
    falla: null as null | 'abrir' | 'guardar' | 'a_medias',
    /** Cuántos bytes salen con cada calidad; sin decirlo, 41 000, como una foto normal. */
    pesos: {} as Record<string, number>,
    /** Las calidades pedidas, en orden. */
    calidades: [] as (number | undefined)[],
    /** De qué tamaño quedó cada imagen al abrirla. */
    abiertas: [] as [number, number][],
    /** Mientras esté puesta, no termina. */
    espera: null as Promise<void> | null,
  },
  /** La app muere después de `quedan` pasos más; `null`, no muere. */
  muerte: { quedan: null as number | null, muerta: false },
  cuenta: 0,
});

const global_ = globalThis as { fotosDePrueba?: ReturnType<typeof inicial> };
export const celular = (global_.fotosDePrueba ??= inicial());

export function prepararModulos() {
  Object.assign(celular, inicial());
  celular.carpetas.add(CACHE);
}

export const CACHE = 'file:///pasajeros/';

// ---------------------------------------------------------------- morir a la mitad

const NUNCA = new Promise<never>(() => {});

/** Un paso del celular. Muerta la app, ninguno termina. Devuelve si este es el que la mató. */
export function paso(): 'sigue' | 'muere' | 'muerta' {
  const { muerte } = celular;
  if (muerte.muerta) return 'muerta';
  if (muerte.quedan === null) return 'sigue';
  if (muerte.quedan > 0) {
    muerte.quedan -= 1;
    return 'sigue';
  }
  muerte.muerta = true;
  return 'muere';
}

async function pasoLento<T>(hacer: () => T, aMedias: () => void = () => {}): Promise<T> {
  await Promise.resolve();
  const como = paso();
  if (como === 'muere') aMedias();
  if (como !== 'sigue') return NUNCA;
  return hacer();
}

function pasoSeguido<T>(hacer: () => T): T {
  if (paso() !== 'sigue') throw new Error('Ese proceso de la app ya terminó');
  return hacer();
}

// ---------------------------------------------------------------- las imágenes inventadas

/**
 * Los bytes de una imagen inventada: empiezan y terminan como un JPEG, y dentro dicen, en letras,
 * cuál es. No es una foto de verdad.
 */
export function jpeg(que: string, bytes = 2000): Uint8Array {
  const todo = new Uint8Array(bytes).fill(0x20);
  todo.set([0xff, 0xd8, 0xff, 0xe0]);
  todo.set(Buffer.from(que, 'latin1'), 4);
  todo.set([0xff, 0xd9], bytes - 2);
  return todo;
}
/** Lo que dicen sus letras. */
export const queDice = (bytes: Uint8Array | undefined) =>
  bytes && Buffer.from(bytes.slice(4, 200)).toString('latin1').trim();

/** La que hizo el achicador: qué foto es, cuánto mide y qué parte de la original muestra. */
export type Hecha = { n: number; mide: [number, number]; de: Recorte; girada: number };
export const laHecha = (bytes: Uint8Array | undefined) =>
  JSON.parse(queDice(bytes) ?? 'null') as Hecha | null;

/** Todas las direcciones con algo guardado. */
export const enDisco = () => [...celular.disco.keys()].sort();

function anotarImagen(uri: string, imagen: { n: number; width: number; height: number }) {
  celular.imagenes.set(uri, imagen);
  celular.disco.set(uri, jpeg(`original ${imagen.n}`));
}

// ---------------------------------------------------------------- expo-file-system

type Parte = string | { uri: string };
const unir = (partes: Parte[]) =>
  partes
    .map((p) => (typeof p === 'string' ? p : p.uri))
    .reduce((antes, p) => `${antes.replace(/\/+$/, '')}/${p.replace(/^\/+/, '')}`);
const conBarra = (uri: string) => `${uri.replace(/\/+$/, '')}/`;
const suCarpeta = (uri: string) => uri.replace(/[^/]+\/?$/, '');

function exigirCarpeta(uri: string, crearla = false) {
  if (celular.carpetas.has(uri)) return;
  if (!crearla) throw new Error(`No existe la carpeta de ${uri}`);
  for (let c = uri; c.startsWith(CACHE); c = suCarpeta(c)) celular.carpetas.add(c);
}

type Contenido = string | Uint8Array | ArrayBuffer;
const aBytes = (que: Contenido, opciones?: { encoding?: string }) =>
  typeof que === 'string'
    ? new Uint8Array(Buffer.from(que, opciones?.encoding === 'base64' ? 'base64' : 'utf8'))
    : new Uint8Array(que instanceof ArrayBuffer ? que.slice(0) : Uint8Array.from(que));

class File {
  uri: string;
  constructor(...partes: Parte[]) {
    this.uri = unir(partes);
  }
  private leer() {
    const bytes = celular.disco.get(this.uri);
    if (!bytes) throw new Error('El archivo no existe');
    return bytes;
  }
  private poner(bytes: Uint8Array) {
    exigirCarpeta(suCarpeta(this.uri));
    if (celular.lleno) throw new Error('No space left on device');
    celular.disco.set(this.uri, bytes);
  }
  private pasarA(destino: { uri: string }, opciones: { overwrite?: boolean } = {}, mover: boolean) {
    const bytes = this.leer();
    const nueva = destino instanceof Directory ? unir([destino, this.name]) : destino.uri;
    exigirCarpeta(suCarpeta(nueva));
    if (celular.disco.has(nueva) && !opciones.overwrite) throw new Error('El destino ya existe');
    if (celular.lleno && !mover) throw new Error('No space left on device');
    celular.disco.set(nueva, bytes);
    if (!mover) return;
    celular.disco.delete(this.uri);
    this.uri = nueva;
  }
  get exists() {
    return celular.disco.has(this.uri);
  }
  get size() {
    return celular.disco.get(this.uri)?.length ?? 0;
  }
  get name() {
    return this.uri.split('/').pop()!;
  }
  get parentDirectory(): Directory {
    return new Directory(suCarpeta(this.uri));
  }
  info() {
    return this.exists ? { exists: true, uri: this.uri, size: this.size } : { exists: false };
  }
  create({ intermediates, overwrite }: { intermediates?: boolean; overwrite?: boolean } = {}) {
    pasoSeguido(() => {
      exigirCarpeta(suCarpeta(this.uri), intermediates);
      if (this.exists && !overwrite) throw new Error('El archivo ya existe');
      this.poner(new Uint8Array());
    });
  }
  write(que: Contenido, opciones?: { encoding?: string }) {
    const bytes = aBytes(que, opciones);
    // Si muere escribiendo, queda la mitad.
    return pasoLento(
      () => this.poner(bytes),
      () => this.poner(bytes.slice(0, bytes.length / 2)),
    );
  }
  writeSync(que: Contenido, opciones?: { encoding?: string }) {
    pasoSeguido(() => this.poner(aBytes(que, opciones)));
  }
  bytes() {
    return pasoLento(() => Uint8Array.from(this.leer()));
  }
  bytesSync() {
    return pasoSeguido(() => Uint8Array.from(this.leer()));
  }
  async arrayBuffer() {
    return (await this.bytes()).buffer;
  }
  async base64() {
    return Buffer.from(await this.bytes()).toString('base64');
  }
  delete() {
    pasoSeguido(() => {
      this.leer();
      celular.disco.delete(this.uri);
    });
  }
  copy(destino: { uri: string }, opciones?: { overwrite?: boolean }) {
    return pasoLento(() => this.pasarA(destino, opciones, false));
  }
  copySync(destino: { uri: string }, opciones?: { overwrite?: boolean }) {
    pasoSeguido(() => this.pasarA(destino, opciones, false));
  }
  move(destino: { uri: string }, opciones?: { overwrite?: boolean }) {
    return pasoLento(() => this.pasarA(destino, opciones, true));
  }
  moveSync(destino: { uri: string }, opciones?: { overwrite?: boolean }) {
    pasoSeguido(() => this.pasarA(destino, opciones, true));
  }
  rename(nombre: string) {
    pasoSeguido(() => this.pasarA({ uri: suCarpeta(this.uri) + nombre }, undefined, true));
  }
}

class Directory {
  uri: string;
  constructor(...partes: Parte[]) {
    this.uri = conBarra(unir(partes));
  }
  get exists() {
    return celular.carpetas.has(this.uri);
  }
  get name() {
    return this.uri.split('/').at(-2)!;
  }
  get parentDirectory(): Directory {
    return new Directory(suCarpeta(this.uri));
  }
  create({
    intermediates,
    idempotent,
    overwrite,
  }: { intermediates?: boolean; idempotent?: boolean; overwrite?: boolean } = {}) {
    pasoSeguido(() => {
      if (this.exists && idempotent) return;
      if (this.exists && !overwrite) throw new Error('La carpeta ya existe');
      if (celular.lleno) throw new Error('No space left on device');
      if (this.exists) this.vaciar();
      exigirCarpeta(suCarpeta(this.uri), intermediates);
      celular.carpetas.add(this.uri);
    });
  }
  list() {
    return pasoSeguido(() => {
      if (!this.exists) throw new Error('La carpeta no existe');
      const directa = (uri: string) =>
        uri !== this.uri && suCarpeta(uri) === this.uri;
      return [
        ...[...celular.carpetas].filter(directa).map((uri) => new Directory(uri)),
        ...[...celular.disco.keys()].filter(directa).map((uri) => new File(uri)),
      ];
    });
  }
  private vaciar() {
    for (const uri of celular.disco.keys()) if (uri.startsWith(this.uri)) celular.disco.delete(uri);
    for (const uri of celular.carpetas) if (uri.startsWith(this.uri)) celular.carpetas.delete(uri);
  }
  /** Con todo lo de adentro, como la de verdad. */
  delete() {
    pasoSeguido(() => {
      if (!this.exists) throw new Error('La carpeta no existe');
      this.vaciar();
    });
  }
}

export const archivos = {
  __esModule: true,
  File,
  Directory,
  Paths: {
    get cache() {
      return new Directory(CACHE);
    },
    join: (...partes: Parte[]) => unir(partes),
  },
};

/** Escribe en el celular sin pasar por la app. */
export function dejarArchivo(uri: string, bytes: Uint8Array) {
  exigirCarpeta(suCarpeta(uri), true);
  celular.disco.set(uri, bytes);
}

// ---------------------------------------------------------------- expo-image-picker

const deMas = (que: string) => () => {
  celular.galeria.deMas.push(que);
  return Promise.resolve({ granted: false, canAskAgain: false, status: 'denied' });
};

/** La copia que el selector deja de la elegida. La primera es la número 1, la segunda la 2… */
export const selector = {
  __esModule: true,
  launchImageLibraryAsync: (opciones: Record<string, unknown> = {}) => {
    const { galeria } = celular;
    galeria.opciones.push(opciones);
    if (galeria.falla) return Promise.reject(new Error('Failed to read the picked image'));
    const mide = galeria.elige;
    if (!mide) return Promise.resolve({ canceled: true, assets: null });
    const n = (galeria.elegidas += 1);
    const uri = `${CACHE}ImagePicker/${n}.jpeg`;
    return pasoLento(() => {
      exigirCarpeta(suCarpeta(uri), true);
      anotarImagen(uri, { n, ...mide });
      return { canceled: false, assets: [{ uri, ...mide, type: 'image', mimeType: 'image/jpeg' }] };
    });
  },
  getPendingResultAsync: () => Promise.resolve(null),
  launchCameraAsync: deMas('otra cámara'),
  requestMediaLibraryPermissionsAsync: deMas('permiso de las fotos'),
  requestCameraPermissionsAsync: deMas('permiso de la cámara'),
};

/** Una copia como la del selector, para llamar a `reducir` sin pantallas. */
export function copiaDelSelector(n: number, width: number, height: number): string {
  const uri = `${CACHE}ImagePicker/${n}.jpeg`;
  exigirCarpeta(suCarpeta(uri), true);
  anotarImagen(uri, { n, width, height });
  return uri;
}

// ---------------------------------------------------------------- expo-image-manipulator

type Tomada = { n: number; width: number; height: number };
type Tamano = { width?: number | null; height?: number | null };

function abrir(origen: string | Tomada, maximo: { maxWidth?: number; maxHeight?: number }): Abierta {
  const imagen = typeof origen === 'string' ? celular.imagenes.get(origen) : origen;
  const esta = typeof origen !== 'string' || celular.disco.has(origen);
  if (celular.achicador.falla === 'abrir' || !imagen || !esta) {
    throw new Error('Could not load the image');
  }
  const { n, width, height } = imagen;
  const escala = Math.min(1, (maximo.maxWidth || width) / width, (maximo.maxHeight || height) / height);
  const mide = { width: Math.round(width * escala), height: Math.round(height * escala) };
  celular.achicador.abiertas.push([mide.width, mide.height]);
  return { n, ...mide, de: { x: 0, y: 0, ancho: width, alto: height }, girada: 0 };
}

function cortar(a: Abierta, c: { originX: number; originY: number; width: number; height: number }) {
  const seSale =
    c.originX < 0 || c.originY < 0 || c.width <= 0 || c.height <= 0 ||
    c.originX + c.width > a.width || c.originY + c.height > a.height;
  if (seSale) throw new Error('Invalid crop options have been passed');
  const [x, y] = [a.de.ancho / a.width, a.de.alto / a.height];
  const de = {
    x: a.de.x + c.originX * x,
    y: a.de.y + c.originY * y,
    ancho: c.width * x,
    alto: c.height * y,
  };
  return { ...a, width: c.width, height: c.height, de };
}

function agrandar(a: Abierta, { width, height }: Tamano): Abierta {
  if (!width && !height) return a;
  return {
    ...a,
    width: Math.round(width ?? (a.width * height!) / a.height),
    height: Math.round(height ?? (a.height * width!) / a.width),
  };
}

function imagenHecha(a: Abierta) {
  return {
    width: a.width,
    height: a.height,
    release: () => {},
    saveAsync: async ({ compress, format }: { compress?: number; format?: string } = {}) => {
      const { achicador } = celular;
      achicador.calidades.push(compress);
      const n = (celular.cuenta += 1);
      const uri = `${CACHE}ImageManipulator/${n}.jpg`;
      const hecha: Hecha = { n: a.n, mide: [a.width, a.height], de: a.de, girada: a.girada };
      const bytes = jpeg(JSON.stringify(hecha), achicador.pesos[String(compress)] ?? 41_000);
      // Un PNG no empieza como un JPEG.
      if (format && format !== 'jpeg') bytes.set([0x89, 0x50, 0x4e, 0x47]);
      const guardar = (cuanto: Uint8Array) => {
        exigirCarpeta(suCarpeta(uri), true);
        celular.disco.set(uri, cuanto);
      };
      return pasoLento(
        () => {
          if (achicador.falla === 'guardar' || celular.lleno) {
            // Como el de verdad: el archivo ya se creó cuando se acaba el espacio.
            guardar(new Uint8Array());
            throw new Error('No space left on device');
          }
          guardar(achicador.falla === 'a_medias' ? bytes.slice(0, bytes.length / 2) : bytes);
          celular.imagenes.set(uri, { n: a.n, width: a.width, height: a.height });
          return { uri, width: a.width, height: a.height };
        },
        () => guardar(bytes.slice(0, bytes.length / 2)),
      );
    },
  };
}

function manipulate(origen: string | Tomada, maximo: { maxWidth?: number; maxHeight?: number } = {}) {
  let cambios: ((a: Abierta) => Abierta)[] = [];
  let abierta: Abierta | undefined;
  const contexto = {
    resize: (t: Tamano) => sumar((a) => agrandar(a, t)),
    crop: (c: Parameters<typeof cortar>[1]) => sumar((a) => cortar(a, c)),
    rotate: (grados: number) => sumar((a) => ({ ...a, girada: a.girada + grados })),
    flip: () => sumar((a) => ({ ...a, girada: NaN })),
    reset: () => {
      cambios = [];
      return contexto;
    },
    release: () => {},
    renderAsync: async () => {
      if (celular.achicador.espera) await celular.achicador.espera;
      return pasoLento(() => {
        abierta ??= abrir(origen, maximo);
        return imagenHecha(cambios.reduce((a, cambiar) => cambiar(a), abierta));
      });
    },
  };
  const sumar = (cambio: (a: Abierta) => Abierta) => {
    cambios.push(cambio);
    return contexto;
  };
  return contexto;
}

export const achicador = {
  __esModule: true,
  ImageManipulator: { manipulate },
  SaveFormat: { JPEG: 'jpeg', PNG: 'png', WEBP: 'webp' },
  FlipType: { Vertical: 'vertical', Horizontal: 'horizontal' },
};
