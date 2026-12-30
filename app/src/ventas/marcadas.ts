// Las ventas por revisar (spec 014; contrato/valores.md, «Las marcadas» y «En el celular»). Las comparten
// «Inicio», «Ventas» y su pantalla. No se guardan en el celular: se olvidan con la sesión.
import {
  type Resultado,
  revisarMarcadas,
  type SesionAbierta,
  type VentaMarcada,
  type VentasMarcadas,
  ventasMarcadas,
} from '@mi-bodega/cliente';

import { esDueno, SOLO_EL_DUENO } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion } from '../productos/catalogo';
import { suscribirAnuladas } from './hechas';
import { envioEnCurso, sesionDeVentas, suscribirEntradas, suscribirVentas } from './ventas';

export type Marcadas = {
  /** Primero la última que llegó. */
  ventas: VentaMarcada[];
  /** Cuántas faltan revisar, también las que no se han bajado. */
  nuevas: number;
  estado: 'cargando' | 'lista' | 'sin_conexion' | 'solo_dueno';
  /** Lo que se le dice a quien no es el dueño. */
  mensaje: string | null;
  hayMas: boolean;
  /** No se pudo traer la página siguiente. */
  masFallo: boolean;
};
/** `sin_respuesta` va sin texto: la pantalla nombra el botón como esté en ese momento. */
export type AlRevisar =
  | { estado: 'listo' }
  | { estado: 'sin_respuesta' }
  | { estado: 'fallo'; mensaje: string };

/** Las de una sesión. Al cerrarla o cambiarla se olvida todo. */
type Abierta = {
  sesion: SesionAbierta;
  visto: Marcadas;
  /**
   * Hasta dónde llegan las nuevas que se ven, y desde cuándo. Al final, lo de ahora; antes, lo que se
   * veía hace menos de un segundo.
   */
  cambios: { hasta: number; desde: number }[];
  /** Cuándo se pidió la última vez. */
  pedida: number | null;
  /** El pedido de la primera página que vale; una respuesta de otro se descarta. */
  pedido: Promise<void> | null;
  pedidoDeMas: object | null;
  revisando: Promise<AlRevisar> | null;
  /** Entró alguna en el envío que está en curso: se espera a que termine. */
  entrando: boolean;
  /** Terminó un envío en que entró alguna, y todavía no se han vuelto a pedir. */
  entraron: boolean;
  /** Una página pedida antes de anular puede llegar después. */
  anuladas: Set<string>;
};

const CADA_MS = 60_000;
/** Lo que tarda el dedo en bajar: una lista más nueva no la vio quien toca. */
const DE_VERLA_MS = 1000;
const VACIA: Marcadas = {
  ventas: [],
  nuevas: 0,
  estado: 'cargando',
  mensaje: null,
  hayMas: false,
  masFallo: false,
};
const DE_UN_VENDEDOR: Marcadas = { ...VACIA, estado: 'solo_dueno', mensaje: SOLO_EL_DUENO };

// Todo lo que llega tarde compara la suya con esta: si ya es otra, se descarta.
let abierta: Abierta | null = null;
const suscritos = new Set<() => void>();

/** Con lo que empieza una sesión: a un vendedor no se le pide nada. */
const alAbrir = (sesion: SesionAbierta | null): Marcadas =>
  sesion && !esDueno(sesion) ? DE_UN_VENDEDOR : VACIA;

export const verMarcadas = (): Marcadas => abierta?.visto ?? alAbrir(sesionDeVentas());
/** Si acaban de entrar ventas de la cola y falta pedir las marcadas otra vez. */
export const verEntraron = (): boolean => abierta?.entraron ?? false;

export function suscribirMarcadas(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

const avisarATodos = () => suscritos.forEach((avisar) => avisar());

function publicar(mia: Abierta, cambios: Partial<Marcadas>) {
  if (mia !== abierta) return;
  mia.visto = { ...mia.visto, ...cambios };
  avisarATodos();
}

suscribirVentas(() => {
  if (!abierta || abierta.sesion === sesionDeVentas()) return;
  abierta = null;
  avisarATodos();
});

function laDeAhora(): Abierta | null {
  const sesion = sesionDeVentas();
  if (!sesion) return null;
  if (abierta?.sesion !== sesion) {
    abierta = {
      sesion,
      visto: alAbrir(sesion),
      cambios: [],
      pedida: null,
      pedido: null,
      pedidoDeMas: null,
      revisando: null,
      entrando: false,
      entraron: false,
      anuladas: new Set(),
    };
  }
  return abierta;
}

/** Con la sesión cerrada, la pantalla a la vista va al ingreso. */
function seCerro({ sesion }: Abierta, resultado: Resultado<unknown>): boolean {
  if (resultado.estado !== 'rechazado' || resultado.codigo !== 'sesion_cerrada') return false;
  void perderSesion(sesion.token, resultado);
  return true;
}

// Una vez por envío y no por venta (spec 022): el servidor pudo marcar cualquiera de las que entraron.
suscribirEntradas(() => {
  const mia = abierta;
  if (!mia || mia.entrando) return;
  mia.entrando = true;
  void envioEnCurso().then(() => {
    mia.entrando = false;
    if (mia !== abierta || mia.visto.estado === 'solo_dueno') return;
    mia.entraron = true;
    avisarATodos();
  });
});

/**
 * Al mostrar una pantalla que las usa y al volver a la app: una vez por minuto como máximo. `alEntrar`:
 * si acaban de entrar ventas de la cola, sin esperar el minuto.
 */
export function mostrarMarcadas(alEntrar = false): void {
  const mia = laDeAhora();
  if (!mia) return;
  // En valor absoluto: el reloj del celular puede retroceder.
  const reciente = mia.pedida !== null && Math.abs(Date.now() - mia.pedida) < CADA_MS;
  if (reciente && !(alEntrar && mia.entraron)) return;
  void pedir(mia);
}

/** Siempre pide, o espera al pedido que ya está en camino. */
export function refrescarMarcadas(): void {
  const mia = laDeAhora();
  if (mia && !mia.pedido) void pedir(mia);
}

/** La primera página. Reemplaza al pedido que hubiera en camino. */
function pedir(mia: Abierta): Promise<void> {
  // A quien no es el dueño no se le vuelve a decir nada en esta sesión.
  if (mia.visto.estado === 'solo_dueno') return Promise.resolve();
  mia.pedida = Date.now();
  if (mia.entraron) {
    mia.entraron = false;
    avisarATodos();
  }
  if (mia.cambios.length === 0) publicar(mia, { estado: 'cargando' });
  const pedido = ventasMarcadas(direccionDelServidor(), mia.sesion.token).then((resultado) => {
    if (mia !== abierta || mia.pedido !== pedido) return;
    mia.pedido = null;
    recibir(mia, resultado);
  });
  mia.pedido = pedido;
  return pedido;
}

function recibir(mia: Abierta, resultado: Resultado<VentasMarcadas>) {
  if (seCerro(mia, resultado)) return;
  if (resultado.estado === 'listo') {
    const { ventas, nuevas, hasta, hay_mas } = resultado.datos;
    const { ventas: habia, hayMas, masFallo } = mia.visto;
    // Si se toca con las que ya se bajaron, esas siguen debajo: no se pierde el lugar.
    const ultima = ventas.at(-1)?.venta.id;
    const lugar = habia.findIndex((v) => v.venta.id === ultima);
    const debajo = lugar < 0 ? [] : habia.slice(lugar + 1);
    // Con la misma última, la página siguiente sigue yendo a continuación. Si cambió, dejaría un hueco.
    const cambioLaUltima = debajo.length === 0 && ultima !== habia.at(-1)?.venta.id;
    const quedanMas = debajo.length > 0 ? hayMas : hay_mas;
    const pedirOtra = cambioLaUltima && (mia.pedidoDeMas !== null || masFallo);
    if (cambioLaUltima) mia.pedidoDeMas = null;
    anotarCambio(mia, hasta);
    publicar(mia, {
      ventas: juntar(mia, ventas, debajo),
      nuevas,
      estado: 'lista',
      hayMas: quedanMas,
      masFallo: masFallo && !cambioLaUltima && quedanMas,
    });
    if (pedirOtra) traerMasMarcadas();
    return;
  }
  if (resultado.estado === 'rechazado' && resultado.codigo === 'solo_dueno') {
    mia.cambios = [];
    mia.pedidoDeMas = null;
    return publicar(mia, { ...VACIA, estado: 'solo_dueno', mensaje: resultado.mensaje });
  }
  publicar(mia, { estado: 'sin_conexion' });
}

// En valor absoluto: el reloj del celular puede retroceder.
const yaSeVeia = ({ desde }: { desde: number }) => Math.abs(Date.now() - desde) >= DE_VERLA_MS;

function anotarCambio(mia: Abierta, hasta: number) {
  if (mia.cambios.at(-1)?.hasta === hasta) return;
  const recientes = mia.cambios.filter((cambio) => !yaSeVeia(cambio));
  mia.cambios = [
    ...mia.cambios.filter(yaSeVeia).slice(-1),
    ...recientes,
    { hasta, desde: Date.now() },
  ];
}

/** Lo que se veía hace un segundo; si no había lista, lo de ahora. `undefined`: no hay lista. */
const loQueVio = ({ cambios }: Abierta) =>
  (cambios.filter(yaSeVeia).at(-1) ?? cambios.at(-1))?.hasta;

/** Van de la última que llegó a la primera: debajo de una ya revisada no hay nuevas. */
function juntar({ anuladas }: Abierta, arriba: VentaMarcada[], debajo: VentaMarcada[]) {
  const puedeHaberNuevas = arriba.at(-1)?.nueva ?? true;
  return [
    ...arriba,
    ...debajo.map((v) => ({ ...v, nueva: v.nueva && puedeHaberNuevas })),
  ].map((v) => (anuladas.has(v.venta.id) ? comoAnulada(v) : v));
}

const comoAnulada = (v: VentaMarcada): VentaMarcada => ({
  ...v,
  venta: { ...v.venta, anulada: true },
});

export function traerMasMarcadas(): void {
  const mia = abierta;
  const ultima = mia?.visto.ventas.at(-1)?.venta.id;
  if (mia && ultima && mia.visto.hayMas && !mia.pedidoDeMas) void traerDesde(mia, ultima);
}

async function traerDesde(mia: Abierta, ultima: string): Promise<void> {
  const mio = (mia.pedidoDeMas = {});
  publicar(mia, { masFallo: false });
  const resultado = await ventasMarcadas(direccionDelServidor(), mia.sesion.token, ultima);
  // Si en medio cambió la lista, esta página ya no va a continuación.
  if (mia !== abierta || mia.pedidoDeMas !== mio) return;
  mia.pedidoDeMas = null;
  if (seCerro(mia, resultado)) return;
  if (resultado.estado !== 'listo') return publicar(mia, { masFallo: true });
  const { ventas } = mia.visto;
  const yaEstan = new Set(ventas.map((v) => v.venta.id));
  // `nuevas` y `hasta` siguen siendo los de la primera: van juntos.
  publicar(mia, {
    ventas: juntar(
      mia,
      ventas,
      resultado.datos.ventas.filter((v) => !yaEstan.has(v.venta.id)),
    ),
    hayMas: resultado.datos.hay_mas,
  });
}

/** Todas las nuevas que vio pasan a revisadas. Dos toques hacen un solo pedido. */
export function revisarLasMarcadas(): Promise<AlRevisar> {
  const mia = abierta;
  const hasta = mia ? loQueVio(mia) : undefined;
  if (!mia || hasta === undefined) return Promise.resolve({ estado: 'sin_respuesta' });
  mia.revisando ??= enviarRevision(mia, hasta).finally(() => {
    mia.revisando = null;
  });
  return mia.revisando;
}

async function enviarRevision(mia: Abierta, hasta: number): Promise<AlRevisar> {
  const resultado = await revisarMarcadas(direccionDelServidor(), mia.sesion.token, hasta);
  if (resultado.estado === 'sin_conexion') return { estado: 'sin_respuesta' };
  if (resultado.estado === 'rechazado') {
    if (mia === abierta) seCerro(mia, resultado);
    return { estado: 'fallo', mensaje: resultado.mensaje };
  }
  if (mia !== abierta) return { estado: 'listo' };
  publicar(mia, {
    nuevas: resultado.datos.nuevas,
    // Si hay otra lista más nueva, sus nuevas las dice el pedido que sigue.
    ...(mia.cambios.at(-1)?.hasta === hasta
      ? { ventas: mia.visto.ventas.map((v) => ({ ...v, nueva: false })) }
      : {}),
  });
  // Pudo llegar otra; y una lista pedida antes de revisar ya no vale.
  void pedir(mia);
  return { estado: 'listo' };
}

// Se ve anulada en este momento, y lo que dice cada motivo cambia con ella.
suscribirAnuladas((id) => {
  const mia = abierta;
  if (!mia || mia.anuladas.has(id)) return;
  mia.anuladas.add(id);
  const { ventas } = mia.visto;
  if (ventas.find((v) => v.venta.id === id)?.venta.anulada) return;
  publicar(mia, { ventas: ventas.map((v) => (v.venta.id === id ? comoAnulada(v) : v)) });
  void pedir(mia);
});
