// «Atrás» va de una bodega, o de su formulario, a la lista. En el historial solo queda la marca de que
// se miraba una; cuál, vive en la memoria y se olvida al cerrar la sesión. La dirección nunca cambia.
import { useSyncExternalStore } from 'react';

import { crearAvisos } from './avisos';

const MARCA = 'bodega';
const { avisar, suscribir } = crearAvisos();

/** La que se mira; `null` es la lista. */
let abierta: string | null = null;
/** La última que se miró, para «Adelante». */
let ultima: string | null = null;
let volviendo = false;

const hayMarca = () => window.history.state === MARCA;

function alMoverse() {
  volviendo = false;
  abierta = hayMarca() ? ultima : null;
  avisar();
}

export function abrirBodega(id: string): void {
  // Un «Volver» que todavía no termina la cerraría.
  if (volviendo) return;
  abierta = ultima = id;
  if (!hayMarca()) window.history.pushState(MARCA, '');
  avisar();
}

/** «Volver»: lo mismo que «Atrás». Dos toques seguidos no salen del panel. */
export function volverALaLista(): void {
  if (abierta === null || volviendo) return;
  volviendo = true;
  window.history.back();
}

/** Al cerrar la sesión: ni «Atrás» ni «Adelante» muestran nada de antes. */
export function olvidarHistorial(): void {
  abierta = ultima = null;
  volviendo = false;
  avisar();
}

function escuchar(oyente: () => void) {
  const dejar = suscribir(oyente);
  window.addEventListener('popstate', alMoverse);
  return () => {
    dejar();
    window.removeEventListener('popstate', alMoverse);
  };
}

/** El `id` de la bodega que se mira, o `null` si es la lista. Úsalo en un solo lugar: el que elige. */
export const useBodegaAbierta = (): string | null => useSyncExternalStore(escuchar, () => abierta);
