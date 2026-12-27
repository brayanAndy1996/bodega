// Lo que entrega un celular al que le cerraron la sesión (spec 014; contrato/valores.md, «En el
// celular»). El envío y lo que se ve son los de `ventas.ts`: aquí solo se decide con qué pases y cuándo.
import { AppState } from 'react-native';

import { haySesion, pasesParaEntregar } from '../acceso/sesion';
import {
  abrirSinSesion,
  cerrarSinSesion,
  type ConQueEntregar,
  enviarPendientes,
  verAvance,
} from './ventas';

export type Entrega = {
  /** `esperando`: se enviarán solas. `al_entrar`: todas necesitan que alguien vuelva a entrar. */
  estado: 'enviando' | 'esperando' | 'al_entrar' | 'listo';
  faltan: number;
  /** Cuántas de `faltan` no salen hasta volver a entrar. */
  alEntrar: number;
  /** Las que entraron desde que se abrió. */
  entregadas: number;
};

const CADA_MS = 30_000;

/** Solo se entrega si de verdad no hay una sesión: no poder leerla no es no tenerla. */
async function pasesSinSesion(): Promise<ConQueEntregar> {
  const hay = await haySesion();
  if (hay === 'si') return 'hay_sesion';
  return (hay === 'no' ? await pasesParaEntregar() : null) ?? 'no_se_pudo_leer';
}

/** Cada 30 segundos con la app a la vista, y al volver a ella. */
function seguir(): () => void {
  const probar = () => void enviarPendientes();
  let reloj = setInterval(probar, CADA_MS);
  const oyente = AppState.addEventListener('change', (estado) => {
    clearInterval(reloj);
    if (estado !== 'active') return;
    reloj = setInterval(probar, CADA_MS);
    probar();
  });
  return () => {
    clearInterval(reloj);
    oyente.remove();
  };
}

/**
 * Se puede llamar cada vez que se muestra la pantalla. Termina al leer lo guardado; el envío sigue
 * después, hasta `cerrarEntrega` o hasta que alguien entre.
 */
export const abrirEntrega = (): Promise<void> => abrirSinSesion(pasesSinSesion, seguir);

/**
 * También olvida que el servidor pidió volver a entrar: al abrirla otra vez, prueba. No hace falta
 * llamarla al entrar, porque `abrirVentas` la reemplaza.
 */
export const cerrarEntrega = (): void => cerrarSinSesion();

let vista: Entrega | null = null;

/** `null`: no hay nada que decir. Es el mismo objeto mientras no cambie. */
export function verEntrega(): Entrega | null {
  const ahora = calcular();
  if (JSON.stringify(ahora) !== JSON.stringify(vista)) vista = ahora;
  return vista;
}

function calcular(): Entrega | null {
  const avance = verAvance();
  if (!avance) return null;
  const { faltan, alEntrar, entregadas, enviando } = avance;
  if (faltan === 0) return entregadas > 0 ? { estado: 'listo', faltan, alEntrar, entregadas } : null;
  const estado = enviando ? 'enviando' : alEntrar < faltan ? 'esperando' : 'al_entrar';
  return { estado, faltan, alEntrar, entregadas };
}
