// Las fotos de los productos en el celular (spec 019; contrato/valores.md, «Las guardadas»). Se baja
// solo la que está a la vista y falta. `catalogo.ts` abre, cierra y borra: aquí no se sabe de sesiones.
import { bajarFoto, type SesionAbierta } from '@mi-bodega/cliente';
import { useCallback, useSyncExternalStore } from 'react';

import { direccionDelServidor } from '../conexion/direccion';
import { crearFila } from '../productos/fila';
import {
  type Archivos,
  borrarTodas,
  cargarArchivos,
  GUARDADAS,
  loQueHay,
  quitar,
  quitarArchivo,
} from './disco';

const A_LA_VEZ = 2;
const PESO_MAXIMO = 300_000;
const OTRA_VEZ_MS = 30_000;
const FIN = '.jpg';

/** Las de una sesión. Al salir o cambiar de cuenta se crean otras. */
type Abiertas = {
  token: string;
  bodega: string;
  /** Las que ya están en el celular, con su dirección. */
  hay: Map<string, string>;
  /** Las que ya estaban al abrir: de estas se borran las que sobren. */
  deAntes: string[];
  /** Ya se sabe cuáles hay. */
  leidas: boolean;
  conSenal: boolean;
  bajando: number;
  /** Las que están llegando y las que fallaron hace poco: no se piden. */
  apartadas: Set<string>;
  /** Las que el servidor no tiene, o que llegaron dos veces sin servir: no se piden más. */
  sinRemedio: Set<string>;
  /** Las que ya llegaron una vez y no se pudieron guardar o abrir. */
  noSirvieron: Set<string>;
  relojes: Set<ReturnType<typeof setTimeout>>;
};

// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abiertas: Abiertas | null = null;
/** Quién muestra cada foto. La última que apareció va al final. */
const aLaVista = new Map<string, Set<() => void>>();
// Todo lo que toca las carpetas pasa por aquí: lo que se escribe tarde no queda después de borrar.
const enFila = crearFila();

/** La dirección del archivo; `null` mientras no está. Si falta, la pide. */
export function useFoto(id?: string): string | null {
  const suscribir = useCallback((avisar: () => void) => mirar(id, avisar), [id]);
  return useSyncExternalStore(suscribir, () => (id && abiertas?.hay.get(id)) || null);
}

/** El archivo está y no se puede abrir: se borra y se baja otra vez, una sola. */
export function fotoDanada(id: string): void {
  const mio = abiertas;
  // Dos filas con la misma avisan las dos.
  if (!mio?.hay.delete(id)) return;
  noSirvio(mio, id);
  void enFila(async () => {
    const archivos = await cargarArchivos();
    if (archivos && mio === abiertas && !mio.hay.has(id)) quitar(archivoDe(archivos, mio, id));
  });
  avisar(id);
  pedirLasQueFaltan();
}

/** La que se acaba de poner queda con las guardadas, y no se baja. `uri` deja de existir. */
export async function guardarPuesta(token: string, id: string, uri: string): Promise<void> {
  const mio = abiertas?.token === token ? abiertas : null;
  mio?.apartadas.add(id);
  await enFila(async () => {
    const archivos = await cargarArchivos();
    if (!archivos) return;
    try {
      if (mio && mio === abiertas) {
        carpetaDe(archivos, mio).create({ intermediates: true, idempotent: true });
        const archivo = archivoDe(archivos, mio, id);
        await new archivos.File(uri).move(archivo, { overwrite: true });
        yaEsta(mio, id, archivo.uri);
      }
    } catch {
      // Se bajará como las demás.
    }
    quitarArchivo(archivos, uri);
  });
  if (!mio) return;
  mio.apartadas.delete(id);
  pedirLasQueFaltan();
}

// ---------------------------------------------------------------- lo que dice el catálogo

/** Lee cuáles hay y borra las de las demás bodegas. */
export function abrirFotos({ token, bodega }: SesionAbierta): void {
  cerrarFotos();
  const mio: Abiertas = {
    token,
    bodega: bodega.id,
    hay: new Map(),
    deAntes: [],
    leidas: false,
    conSenal: false,
    bajando: 0,
    apartadas: new Set(),
    sinRemedio: new Set(),
    noSirvieron: new Set(),
    relojes: new Set(),
  };
  abiertas = mio;
  void enFila(async () => {
    const archivos = await cargarArchivos();
    if (!archivos || mio !== abiertas) return;
    try {
      leerCarpetas(archivos, mio);
    } finally {
      mio.leidas = true;
      mio.deAntes.forEach(avisar);
      pedirLasQueFaltan();
    }
  });
}

/** Si el servidor contestó a la última bajada: sin internet no se pide ninguna. */
export function haySenal(hay: boolean): void {
  if (!abiertas) return;
  abiertas.conSenal = hay;
  pedirLasQueFaltan();
}

/** La lista ya se bajó entera: de las que había al abrir quedan solo las suyas. */
export function dejarSoloLasDe(productos: () => { foto?: string | null }[]): void {
  const mio = abiertas;
  void enFila(async () => {
    if (mio !== abiertas || !mio?.deAntes.length) return;
    const archivos = await cargarArchivos();
    if (!archivos || mio !== abiertas) return;
    const suyas = new Set(productos().map((p) => p.foto));
    const sobran = mio.deAntes.filter((id) => !suyas.has(id));
    mio.deAntes = [];
    for (const id of sobran) {
      mio.hay.delete(id);
      quitar(archivoDe(archivos, mio, id));
      avisar(id);
    }
  });
}

/** Olvida lo que hay en memoria; los archivos quedan. */
export function cerrarFotos(): void {
  const mio = abiertas;
  abiertas = null;
  mio?.relojes.forEach(clearTimeout);
  mio?.hay.forEach((_, id) => avisar(id));
}

/** Al salir y con la sesión cerrada. Nunca lanza. */
export async function borrarFotos(): Promise<void> {
  cerrarFotos();
  await enFila(borrarTodas);
}

// ---------------------------------------------------------------- bajar

function mirar(id: string | undefined, avisarle: () => void): () => void {
  if (!id) return () => {};
  const suyos = aLaVista.get(id) ?? new Set();
  suyos.add(avisarle);
  aLaVista.delete(id);
  aLaVista.set(id, suyos);
  pedirLasQueFaltan();
  return () => {
    suyos.delete(avisarle);
    if (suyos.size === 0 && aLaVista.get(id) === suyos) aLaVista.delete(id);
  };
}

const avisar = (id: string) => aLaVista.get(id)?.forEach((avisarle) => avisarle());

/** De a 2, primero la última que apareció. */
function pedirLasQueFaltan() {
  const mio = abiertas;
  if (!mio?.leidas || !mio.conSenal || mio.bajando >= A_LA_VEZ) return;
  const falta = (id: string) =>
    !mio.hay.has(id) && !mio.apartadas.has(id) && !mio.sinRemedio.has(id);
  const faltan = [...aLaVista.keys()].filter(falta).reverse();
  for (const id of faltan.slice(0, A_LA_VEZ - mio.bajando)) void bajar(mio, id);
}

async function bajar(mio: Abiertas, id: string): Promise<void> {
  mio.bajando += 1;
  mio.apartadas.add(id);
  const resultado = await bajarFoto(direccionDelServidor(), mio.token, id);
  if (mio !== abiertas) return;
  if (resultado.estado === 'listo') {
    if (sirve(resultado.datos)) await enFila(() => guardar(mio, id, resultado.datos));
    if (!mio.hay.has(id)) noSirvio(mio, id);
  } else if (resultado.estado === 'rechazado' && resultado.codigo === 'foto_no_existe') {
    mio.sinRemedio.add(id);
  }
  if (mio !== abiertas) return;
  mio.bajando -= 1;
  if (mio.hay.has(id) || mio.sinRemedio.has(id)) mio.apartadas.delete(id);
  else repetirLuego(mio, id);
  pedirLasQueFaltan();
}

/** Llegó y no se pudo guardar o abrir. A la segunda no se pide más: cada vez gasta datos. */
const noSirvio = (mio: Abiertas, id: string) =>
  (mio.noSirvieron.has(id) ? mio.sinRemedio : mio.noSirvieron).add(id);

function repetirLuego(mio: Abiertas, id: string) {
  const reloj = setTimeout(() => {
    mio.relojes.delete(reloj);
    mio.apartadas.delete(id);
    pedirLasQueFaltan();
  }, OTRA_VEZ_MS);
  mio.relojes.add(reloj);
}

const sirve = (jpeg: Uint8Array) =>
  jpeg[0] === 0xff && jpeg[1] === 0xd8 && jpeg[2] === 0xff && jpeg.length <= PESO_MAXIMO;

// ---------------------------------------------------------------- las carpetas

const carpetaDe = ({ Directory, Paths }: Archivos, { bodega }: Abiertas) =>
  new Directory(Paths.cache, GUARDADAS, bodega);
const archivoDe = (archivos: Archivos, mio: Abiertas, id: string) =>
  new archivos.File(carpetaDe(archivos, mio), id + FIN);

function leerCarpetas(archivos: Archivos, mio: Abiertas) {
  const { Directory, Paths } = archivos;
  for (const una of loQueHay(new Directory(Paths.cache, GUARDADAS))) {
    if (una.name !== mio.bodega) quitar(una);
  }
  for (const archivo of loQueHay(carpetaDe(archivos, mio))) {
    const { name, uri } = archivo;
    // La app murió escribiéndola.
    if (!name.endsWith(FIN)) {
      quitar(archivo);
      continue;
    }
    const id = name.slice(0, -FIN.length);
    mio.hay.set(id, uri);
    mio.deAntes.push(id);
  }
}

/** Con otro nombre hasta que está entera: si la app muere a la mitad, no parece una foto. */
async function guardar(mio: Abiertas, id: string, jpeg: Uint8Array): Promise<void> {
  const archivos = await cargarArchivos();
  if (!archivos || mio !== abiertas) return;
  const carpeta = carpetaDe(archivos, mio);
  const nueva = new archivos.File(carpeta, `${id}.tmp`);
  try {
    carpeta.create({ intermediates: true, idempotent: true });
    await nueva.write(jpeg);
    if (nueva.size !== jpeg.length) throw new Error('No entró entera');
    const archivo = archivoDe(archivos, mio, id);
    await nueva.move(archivo, { overwrite: true });
    yaEsta(mio, id, archivo.uri);
  } catch {
    quitar(new archivos.File(carpeta, `${id}.tmp`));
  }
}

function yaEsta(mio: Abiertas, id: string, uri: string) {
  if (mio !== abiertas) return;
  // Con otra dirección, el celular no usa la copia dañada que tiene en memoria.
  mio.hay.set(id, mio.noSirvieron.has(id) ? `${uri}?otra` : uri);
  avisar(id);
}
