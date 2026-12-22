import type { SesionAbierta } from '@mi-bodega/cliente';
import { type Href, useRouter } from 'expo-router';
import { useEffect, useState } from 'react';

import { olvidarRecados } from '../productos/recados';
import { leerSesion, olvidarSesion } from './sesion';

type Router = ReturnType<typeof useRouter>;

export const NO_PUDO_CERRAR = 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.';

/** Cambia de pantalla sin dejar ninguna atrás: tras entrar o salir no se puede volver. */
export function irSinVuelta(router: Router, destino: Href) {
  // Lo que quedó sin decir era de quien estaba antes.
  sinDecir = null;
  olvidarRecados();
  if (router.canDismiss()) router.dismissAll();
  router.replace(destino);
}

/** El servidor dio `sesion_cerrada` a ese token. Solo si era la sesión guardada se va al ingreso. */
export async function cerradaPorElServidor(router: Router, token: string) {
  const resultado = await olvidarSesion(token, 'servidor');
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

export type AvisoDelPin = { texto: string; bueno?: boolean };

// En qué quedó el cambio de PIN, para que lo diga Ajustes: quien vuelve atrás sin esperar la
// respuesta también tiene que saberlo. No viaja en la dirección: un enlace ajeno podría ponerlo.
let sinDecir: AvisoDelPin | null = null;
let decir: ((aviso: AvisoDelPin) => void) | null = null;

export function dejarAvisoDelPin(aviso: AvisoDelPin) {
  if (decir) decir(aviso);
  else sinDecir = aviso;
}

/** Entrega lo que haya sin decir y, hasta que se llame a la función devuelta, lo que llegue. */
export function recibirAvisoDelPin(alLlegar: (aviso: AvisoDelPin | null) => void) {
  alLlegar(sinDecir);
  sinDecir = null;
  decir = alLlegar;
  return () => {
    decir = null;
  };
}
