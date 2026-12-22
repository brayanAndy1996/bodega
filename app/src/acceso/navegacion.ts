import type { SesionAbierta } from '@mi-bodega/cliente';
import { type Href, useRouter } from 'expo-router';
import { useEffect, useState } from 'react';

import { leerSesion, olvidarSesion } from './sesion';

type Router = ReturnType<typeof useRouter>;

export const NO_PUDO_CERRAR = 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.';

/** Cambia de pantalla sin dejar ninguna atrás: tras entrar o salir no se puede volver. */
export function irSinVuelta(router: Router, destino: Href) {
  if (router.canDismiss()) router.dismissAll();
  router.replace(destino);
}

/** El servidor dio `sesion_cerrada` a ese token. Solo si era la sesión guardada se va al ingreso. */
export async function cerradaPorElServidor(router: Router, token: string) {
  const resultado = await olvidarSesion(token);
  if (resultado === 'borrada') {
    irSinVuelta(router, { pathname: '/ingreso', params: { cerrada: 'si' } });
  }
  return resultado;
}

/** La sesión guardada, `null` mientras se lee. Sin sesión va a la bienvenida. */
export function useSesion(): SesionAbierta | null {
  const router = useRouter();
  const [sesion, setSesion] = useState<SesionAbierta | null>(null);

  useEffect(() => {
    void leerSesion().then((guardada) => {
      if (guardada) setSesion(guardada);
      else irSinVuelta(router, '/');
    });
  }, [router]);

  return sesion;
}

// Marca de «el PIN cambió», de una pantalla a otra. No viaja en la dirección: un enlace ajeno
// podría ponerla.
let pinCambiado = false;

export function marcarPinCambiado() {
  pinCambiado = true;
}

export function tomarPinCambiado(): boolean {
  const marca = pinCambiado;
  pinCambiado = false;
  return marca;
}
