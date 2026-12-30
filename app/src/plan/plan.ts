// El plan de la bodega (spec 022; contrato/valores.md, «En el celular»). Lo comparten «Inicio», «Ajustes» y
// «Mi plan». No se guarda en el celular: se olvida con la sesión.
import {
  type MiSuscripcion,
  type Resultado,
  type SesionAbierta,
  verSuscripcion,
} from '@mi-bodega/cliente';

import { esDueno, SOLO_EL_DUENO } from '../acceso/rol';
import { direccionDelServidor } from '../conexion/direccion';
import { perderSesion, verCatalogo } from '../productos/catalogo';
import { sesionDeVentas, suscribirVentas } from '../ventas/ventas';

export type MiPlan = {
  /** El último que llegó. `null`: no se sabe, o no es el dueño. */
  plan: MiSuscripcion | null;
  /** `sin_conexion`: el último pedido no llegó, y el plan que hubiera ya no vale para avisar. */
  estado: 'cargando' | 'listo' | 'sin_conexion' | 'no_es_dueno';
  /** Lo que se le dice a quien no es el dueño. */
  mensaje: string | null;
};

/** El de una sesión. Al cerrarla o cambiarla se olvida todo. */
type Abierto = {
  sesion: SesionAbierta;
  visto: MiPlan;
  /** Cuándo se pidió la última vez, y si la bodega estaba en «Solo ver». */
  pedido: { hora: number; soloVer: boolean } | null;
  /** El pedido que vale; una respuesta de otro se descarta. */
  enCamino: object | null;
};

const CADA_MS = 60_000;
const VACIO: MiPlan = { plan: null, estado: 'cargando', mensaje: null };
const DE_UN_VENDEDOR: MiPlan = { plan: null, estado: 'no_es_dueno', mensaje: SOLO_EL_DUENO };

// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abierto: Abierto | null = null;
const suscritos = new Set<() => void>();

/** Con lo que empieza una sesión: a un vendedor no se le pide nada. */
const alAbrir = (sesion: SesionAbierta | null): MiPlan =>
  sesion && !esDueno(sesion) ? DE_UN_VENDEDOR : VACIO;

export const verPlan = (): MiPlan => abierto?.visto ?? alAbrir(sesionDeVentas());

export function suscribirPlan(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

const avisarATodos = () => suscritos.forEach((avisar) => avisar());

function publicar(mio: Abierto, cambios: Partial<MiPlan>) {
  mio.visto = { ...mio.visto, ...cambios };
  avisarATodos();
}

suscribirVentas(() => {
  if (!abierto || abierto.sesion === sesionDeVentas()) return;
  abierto = null;
  avisarATodos();
});

function elDeAhora(): Abierto | null {
  const sesion = sesionDeVentas();
  if (!sesion) return null;
  if (abierto?.sesion !== sesion) {
    abierto = { sesion, visto: alAbrir(sesion), pedido: null, enCamino: null };
  }
  return abierto;
}

/**
 * Al mostrar una pantalla que lo usa y al volver a la app: una vez por minuto como máximo. Si cambió
 * «Solo ver», sin esperar.
 */
export function mostrarPlan(): void {
  const mio = elDeAhora();
  if (!mio) return;
  const { pedido } = mio;
  // En valor absoluto: el reloj del celular puede retroceder.
  const reciente = pedido !== null && Math.abs(Date.now() - pedido.hora) < CADA_MS;
  if (reciente && pedido.soloVer === verCatalogo().soloVer) return;
  void pedir(mio);
}

/** Siempre pide, o espera al pedido que ya está en camino. */
export function refrescarPlan(): void {
  const mio = elDeAhora();
  if (mio && !mio.enCamino) void pedir(mio);
}

/** Reemplaza al pedido que hubiera en camino. */
async function pedir(mio: Abierto): Promise<void> {
  // A quien no es el dueño no se le vuelve a pedir en esta sesión.
  if (mio.visto.estado === 'no_es_dueno') return;
  const este = (mio.enCamino = {});
  mio.pedido = { hora: Date.now(), soloVer: verCatalogo().soloVer };
  if (!mio.visto.plan) publicar(mio, { estado: 'cargando' });
  const resultado = await verSuscripcion(direccionDelServidor(), mio.sesion.token);
  if (mio !== abierto || mio.enCamino !== este) return;
  mio.enCamino = null;
  recibir(mio, resultado);
}

function recibir(mio: Abierto, resultado: Resultado<MiSuscripcion>) {
  if (resultado.estado === 'listo') {
    return publicar(mio, { plan: resultado.datos, estado: 'listo' });
  }
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    // La pantalla a la vista va al ingreso.
    return void perderSesion(mio.sesion.token, resultado);
  }
  if (resultado.estado === 'rechazado' && resultado.codigo === 'solo_dueno') {
    return publicar(mio, { plan: null, estado: 'no_es_dueno', mensaje: resultado.mensaje });
  }
  publicar(mio, { estado: 'sin_conexion' });
}
