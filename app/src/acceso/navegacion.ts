import type { SesionAbierta } from '@mi-bodega/cliente';
import { type Href, useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useEffect, useState } from 'react';

import { type AlEntrar, dejar, olvidarRecados } from '../productos/recados';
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

/** A «Inicio», ya con la sesión guardada, y con lo que tiene que decir una vez. */
export function irAInicio(router: Router, aviso?: AlEntrar) {
  irSinVuelta(router, '/inicio');
  // Después: `irSinVuelta` olvida los recados.
  if (aviso) dejar('alEntrar', aviso);
}

/**
 * A «Ingreso», con lo que dijo el servidor. El mensaje va en memoria; en la dirección, solo la marca
 * de que se cerró.
 */
export function irPorCierre(router: Router, mensaje: string) {
  irSinVuelta(router, { pathname: '/ingreso', params: { cerrada: 'si' } });
  // Después: `irSinVuelta` olvida los recados.
  dejar('cierre', mensaje);
}

/** El servidor dio `sesion_cerrada` a ese token. Solo si era la sesión guardada se va al ingreso. */
export async function cerradaPorElServidor(router: Router, token: string, mensaje: string) {
  const resultado = await olvidarSesion(token, 'servidor');
  if (resultado === 'borrada') irPorCierre(router, mensaje);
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

// En qué quedó el cambio de PIN, para que lo diga la pantalla a la que se vuelve: quien vuelve atrás sin esperar la
// respuesta también tiene que saberlo. No viaja en la dirección: un enlace ajeno podría ponerlo.
let sinDecir: AvisoDelPin | null = null;
let decir: ((aviso: AvisoDelPin) => void) | null = null;

export function dejarAvisoDelPin(aviso: AvisoDelPin) {
  if (decir) decir(aviso);
  else sinDecir = aviso;
}

/** Entrega lo que haya sin decir y, hasta que se llame a la función devuelta, lo que llegue. Ahí se quita. */
export function recibirAvisoDelPin(alLlegar: (aviso: AvisoDelPin | null) => void) {
  alLlegar(sinDecir);
  sinDecir = null;
  decir = alLlegar;
  return () => {
    // La pantalla nueva pudo empezar a recibir antes de que esta terminara.
    if (decir === alLlegar) decir = null;
    alLlegar(null);
  };
}

/** Para una pantalla que lo dice: una vez, mientras esté a la vista. */
export function useAvisoDelPin(): AvisoDelPin | null {
  const [aviso, setAviso] = useState<AvisoDelPin | null>(null);
  useFocusEffect(useCallback(() => recibirAvisoDelPin(setAviso), []));
  return aviso;
}
