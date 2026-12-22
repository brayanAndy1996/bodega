import type { SesionAbierta } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { useCallback, useEffect, useState, useSyncExternalStore } from 'react';

import { cerradaPorElServidor, irSinVuelta } from '../acceso/navegacion';
import { leerSesion } from '../acceso/sesion';
import { abrirCatalogo, suscribirCatalogo, verCatalogo } from './catalogo';

let tokenAbierto = '';
// Varias pantallas ven el mismo `sesion_cerrada`: se atiende una sola vez.
const cierres = new WeakMap<object, ReturnType<typeof cerradaPorElServidor>>();

/** El catálogo de la sesión guardada: cualquier pantalla de productos lo abre. */
export function useCatalogo() {
  const router = useRouter();
  const catalogo = useSyncExternalStore(suscribirCatalogo, verCatalogo);
  // `null` mientras se lee.
  const [sesion, setSesion] = useState<SesionAbierta | null>(null);
  const [noPudoCerrar, setNoPudoCerrar] = useState(false);

  const abrir = useCallback(async () => {
    const guardada = await leerSesion();
    if (!guardada) return irSinVuelta(router, '/');
    setSesion(guardada);
    setNoPudoCerrar(false);
    tokenAbierto = guardada.token;
    await abrirCatalogo(guardada);
  }, [router]);

  useEffect(() => {
    void abrir();
  }, [abrir]);

  const { fallo } = catalogo;
  const cerrada = fallo?.estado === 'rechazado' && fallo.codigo === 'sesion_cerrada';

  useEffect(() => {
    if (!cerrada) return;
    const cierre = cierres.get(fallo) ?? cerradaPorElServidor(router, tokenAbierto);
    cierres.set(fallo, cierre);
    void cierre.then((resultado) => {
      // Ya hay otra sesión: se abre su catálogo.
      if (resultado === 'otra') void abrir();
      if (resultado === 'fallo') setNoPudoCerrar(true);
    });
  }, [cerrada, fallo, router, abrir]);

  return {
    sesion,
    catalogo,
    sinInternet: fallo?.estado === 'sin_conexion',
    noPudoCerrar,
    reintentar: () => void abrir(),
  };
}
