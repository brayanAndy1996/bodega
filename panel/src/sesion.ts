// La sesión del panel. El token vive solo en este archivo, en la memoria: recargar es salir. Las
// pantallas no lo reciben; piden con `conSesion`.
import type { Resultado } from '@mi-bodega/cliente';
import {
  ingresarAlPanel,
  salirDelPanel,
  type IngresoDelPanel,
  type SesionDelPanel,
} from '@mi-bodega/cliente/panel';
import { useSyncExternalStore } from 'react';

import { crearAvisos } from './avisos';
import { olvidarHistorial } from './historial';

const QUIETO_MS = 30 * 60 * 1000;
const CADA_MS = 1000;
const TOQUES = ['pointerdown', 'keydown', 'input', 'wheel'] as const;
const REGRESOS = ['focus', 'pageshow'] as const;

export type Sesion =
  /** `aviso`: por qué se cerró, si lo dijo el servidor. */
  | { estado: 'fuera'; aviso?: string }
  /** `anterior`: cuándo fue su ingreso anterior; vacío si es el primero. */
  | { estado: 'dentro'; usuario: string; anterior?: number | null };

export type Fallo = Exclude<Resultado<never>, { estado: 'listo' }>;

const { avisar, suscribir } = crearAvisos();
let sesion: Sesion = { estado: 'fuera' };
/** Uno por sesión: lo que llega de otra se reconoce porque su pase ya no es este. */
let pase: { token: string } | null = null;
let ultimoToque = { hora: 0, reloj: 0 };
let intervalo: ReturnType<typeof setInterval> | undefined;
let entrando: Promise<Fallo | null> | null = null;

function cambiar(nueva: Sesion) {
  sesion = nueva;
  avisar();
}

const anotarToque = () => {
  ultimoToque = { hora: Date.now(), reloj: performance.now() };
};

/**
 * La hora sigue con la computadora suspendida; el reloj de la página, en algunas, no. Pero la hora se
 * puede atrasar y ese reloj no: vale el que más avanzó.
 */
const quieto = () =>
  Math.max(Date.now() - ultimoToque.hora, performance.now() - ultimoToque.reloj) >= QUIETO_MS;

function revisar() {
  if (pase && quieto()) cerrar();
}

/** Lo primero que se toca después de los 30 minutos no revive la sesión. */
function tocar() {
  revisar();
  if (pase) anotarToque();
}

/**
 * Al irse a otra página, el navegador puede guardar esta entera y traerla con «Atrás»: no debe quedar
 * nada. Cambiar de pestaña, o abrir un enlace en otra, no es irse.
 */
const alIrse = () => cerrar();

function abrir({ token, usuario, anterior }: SesionDelPanel) {
  cerrar();
  pase = { token };
  anotarToque();
  // Cada segundo, y no un solo plazo de 30 minutos: tras suspender la computadora llegaría tarde.
  intervalo = setInterval(revisar, CADA_MS);
  // Antes que cualquier botón (`capture`).
  for (const toque of TOQUES) window.addEventListener(toque, tocar, true);
  for (const regreso of REGRESOS) window.addEventListener(regreso, revisar);
  document.addEventListener('visibilitychange', revisar);
  window.addEventListener('pagehide', alIrse);
  cambiar({ estado: 'dentro', usuario, anterior });
}

function cerrar(aviso?: string) {
  pase = null;
  clearInterval(intervalo);
  for (const toque of TOQUES) window.removeEventListener(toque, tocar, true);
  for (const regreso of REGRESOS) window.removeEventListener(regreso, revisar);
  document.removeEventListener('visibilitychange', revisar);
  window.removeEventListener('pagehide', alIrse);
  olvidarHistorial();
  cambiar({ estado: 'fuera', aviso });
}

/** `null` si entró. Dos toques seguidos son un solo ingreso. */
export function entrar(ingreso: IngresoDelPanel): Promise<Fallo | null> {
  entrando ??= pedirIngreso(ingreso).finally(() => {
    entrando = null;
  });
  return entrando;
}

async function pedirIngreso(ingreso: IngresoDelPanel): Promise<Fallo | null> {
  // Lo que dijo la sesión anterior ya no hace falta.
  cambiar({ estado: 'fuera' });
  const resultado = await ingresarAlPanel(window.location.origin, ingreso);
  if (resultado.estado !== 'listo') return resultado;
  abrir(resultado.datos);
  return null;
}

/** Sale aunque no haya internet: en el servidor la sesión vence sola. */
export function salir(): void {
  const token = pase?.token;
  cerrar();
  if (token) void salirDelPanel(window.location.origin, token);
}

/**
 * Pide con la sesión de ahora: `conSesion((url, token) => verBodega(url, token, id))`. Da `null` si esa
 * sesión se cerró, antes o mientras se esperaba: no hay nada que mostrar, y «Ingreso» ya está a la vista.
 */
export async function conSesion<T>(
  llamar: (url: string, token: string) => Promise<Resultado<T>>,
): Promise<Resultado<T> | null> {
  revisar();
  const mio = pase;
  if (!mio) return null;
  const resultado = await llamar(window.location.origin, mio.token);
  revisar();
  if (pase !== mio) return null;
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    cerrar(resultado.mensaje);
    return null;
  }
  return resultado;
}

export const useSesion = (): Sesion => useSyncExternalStore(suscribir, () => sesion);
