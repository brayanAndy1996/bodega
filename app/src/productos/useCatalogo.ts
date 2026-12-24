import type { Producto, SesionAbierta } from '@mi-bodega/cliente';
import { useRouter } from 'expo-router';
import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from 'react';

import { cerradaPorElServidor, irSinVuelta } from '../acceso/navegacion';
import { leerSesion } from '../acceso/sesion';
import { loQueSeLleva } from '../ventas/lineas';
import { abrirVentas, suscribirVentas, type Ventas, verVentas } from '../ventas/ventas';
import { abrirCatalogo, suscribirCatalogo, verCatalogo } from './catalogo';

let tokenAbierto = '';
// Varias pantallas ven el mismo `sesion_cerrada`: se atiende una sola vez.
const cierres = new WeakMap<object, ReturnType<typeof cerradaPorElServidor>>();

/** El stock que se ve: el del servidor menos lo vendido que falta enviar. */
function conLoVendido(productos: Producto[], porEnviar: Ventas['porEnviar']): Producto[] {
  if (porEnviar.length === 0) return productos;
  const vendidoDe = loQueSeLleva(porEnviar.flatMap((venta) => venta.lineas));
  return productos.map((p) => {
    const vendido = vendidoDe(p);
    return vendido ? { ...p, stock: p.stock - vendido } : p;
  });
}

const verPorEnviar = () => verVentas().porEnviar;

/**
 * El catálogo de la sesión guardada, con el stock que se ve, y sus ventas: cualquier pantalla los
 * abre.
 */
export function useCatalogo() {
  const router = useRouter();
  const delServidor = useSyncExternalStore(suscribirCatalogo, verCatalogo);
  const porEnviar = useSyncExternalStore(suscribirVentas, verPorEnviar);
  // Aparte: cada intento de bajada cambia lo demás, y la lista casi nunca.
  const productos = useMemo(
    () => conLoVendido(delServidor.productos, porEnviar),
    [delServidor.productos, porEnviar],
  );
  const catalogo = useMemo(() => ({ ...delServidor, productos }), [delServidor, productos]);
  // `null` mientras se lee.
  const [sesion, setSesion] = useState<SesionAbierta | null>(null);
  const [noPudoCerrar, setNoPudoCerrar] = useState(false);

  const abrir = useCallback(async () => {
    const guardada = await leerSesion();
    if (!guardada) return irSinVuelta(router, '/');
    setSesion(guardada);
    setNoPudoCerrar(false);
    tokenAbierto = guardada.token;
    // La lista espera a las ventas: si no, el stock saltaría al leerlas.
    await abrirCatalogo(guardada, abrirVentas(guardada));
  }, [router]);

  useEffect(() => {
    void abrir();
  }, [abrir]);

  const { fallo } = catalogo;
  const cerrada = fallo?.estado === 'rechazado' && fallo.codigo === 'sesion_cerrada';

  useEffect(() => {
    if (!cerrada) return;
    const cierre = cierres.get(fallo) ?? cerradaPorElServidor(router, tokenAbierto, fallo.mensaje);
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
