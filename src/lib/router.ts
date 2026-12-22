import { useSyncExternalStore } from 'react';

/**
 * Rutas con «#»: funcionan en cualquier hosting y hacen que el botón «atrás»
 * del celular regrese de pantalla en vez de cerrar la app.
 */
export interface Route {
  path: string[];
  params: URLSearchParams;
}

const listeners = new Set<() => void>();
const notify = () => listeners.forEach((l) => l());
window.addEventListener('popstate', notify);

const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => listeners.delete(listener);
};

export function useRoute(): Route {
  const hash = useSyncExternalStore(subscribe, () => window.location.hash);
  const [path, query] = hash.replace(/^#\/?/, '').split('?');
  return { path: path.split('/').filter(Boolean), params: new URLSearchParams(query) };
}

/** Cuántas pantallas hay detrás de la actual dentro de la app. */
const depth = (): number => window.history.state?.depth ?? 0;

export function go(to: string) {
  if (window.location.hash === `#/${to}`) return;
  window.history.pushState({ depth: depth() + 1 }, '', `#/${to}`);
  notify();
}

/** Cambia de pantalla sin dejar la actual en el historial (p. ej. un formulario ya guardado). */
export function replace(to: string) {
  window.history.replaceState({ depth: depth() }, '', `#/${to}`);
  notify();
}

export function back(fallback: string) {
  if (depth() > 0) window.history.back();
  else replace(fallback);
}
