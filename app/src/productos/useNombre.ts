// El nombre de un producto según su código (spec 018; contrato/valores.md, «Cuándo lo pide la app»).
import { buscarNombre } from '@mi-bodega/cliente';
import { useEffect, useRef, useState } from 'react';

import { leerSesion } from '../acceso/sesion';
import { direccionDelServidor } from '../conexion/direccion';

/** Después de esto la app deja de esperar. */
const ESPERA_MS = 5000;

export type NombreBuscado =
  | { estado: 'nada' | 'buscando' | 'no_esta' }
  | { estado: 'llego'; nombre: string };

/** `null`: cualquier respuesta que no sea un nombre, también un error. Nunca lanza. */
async function pedirNombre(codigo: string): Promise<string | null> {
  const sesion = await leerSesion();
  if (!sesion) return null;
  let reloj: ReturnType<typeof setTimeout> | undefined;
  const tarde = new Promise<null>((resolver) => {
    reloj = setTimeout(() => resolver(null), ESPERA_MS);
  });
  const pedido = buscarNombre(direccionDelServidor(), sesion.token, codigo).then((resultado) =>
    resultado.estado === 'listo' ? resultado.datos.nombre || null : null,
  );
  const nombre = await Promise.race([pedido, tarde]);
  clearTimeout(reloj);
  return nombre;
}

/**
 * Pide el nombre de `codigo` cuando `puede`, una sola vez por código. Lo que ya llegó se sigue
 * diciendo aunque `puede` deje de serlo.
 */
export function useNombre(codigo: string, puede: boolean): NombreBuscado {
  const pedidos = useRef(new Set<string>());
  const [respuestas, setRespuestas] = useState<ReadonlyMap<string, string | null>>(new Map());

  useEffect(() => {
    if (!puede || pedidos.current.has(codigo)) return;
    pedidos.current.add(codigo);
    void pedirNombre(codigo).then((nombre) =>
      setRespuestas((antes) => new Map(antes).set(codigo, nombre)),
    );
  }, [codigo, puede]);

  const nombre = respuestas.get(codigo);
  if (nombre) return { estado: 'llego', nombre };
  if (nombre === null) return { estado: 'no_esta' };
  return { estado: puede ? 'buscando' : 'nada' };
}
