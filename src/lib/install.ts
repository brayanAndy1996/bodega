import { useSyncExternalStore } from 'react';

interface InstallEvent extends Event {
  prompt: () => Promise<unknown>;
}

let pending: InstallEvent | null = null;
const listeners = new Set<() => void>();
const set = (event: InstallEvent | null) => {
  pending = event;
  listeners.forEach((l) => l());
};

// Android avisa una sola vez, al cargar, que la app se puede instalar.
window.addEventListener('beforeinstallprompt', (e) => {
  e.preventDefault();
  set(e as InstallEvent);
});
window.addEventListener('appinstalled', () => set(null));

export function useInstall(): (() => void) | null {
  const event = useSyncExternalStore((l) => { listeners.add(l); return () => listeners.delete(l); }, () => pending);
  return event && (() => { set(null); void event.prompt(); });
}

const isStandalone = () =>
  window.matchMedia('(display-mode: standalone)').matches || (navigator as { standalone?: boolean }).standalone === true;

/** En iPhone la app instalada no comparte datos con Safari: hay que instalarla antes de empezar. */
export const needsIosInstall = () =>
  !isStandalone() && (/iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1));
