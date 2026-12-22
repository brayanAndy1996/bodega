import type { Href, useRouter } from 'expo-router';

/** Cambia de pantalla sin dejar ninguna atrás: tras entrar o salir no se puede volver. */
export function irSinVuelta(router: ReturnType<typeof useRouter>, destino: Href) {
  if (router.canDismiss()) router.dismissAll();
  router.replace(destino);
}
