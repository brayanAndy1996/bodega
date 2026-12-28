/** Quiénes esperan enterarse de un cambio. `suscribir` tiene la forma que pide `useSyncExternalStore`. */
export function crearAvisos() {
  const oyentes = new Set<() => void>();
  return {
    avisar: () => oyentes.forEach((oyente) => oyente()),
    suscribir: (oyente: () => void) => {
      oyentes.add(oyente);
      return () => void oyentes.delete(oyente);
    },
  };
}
