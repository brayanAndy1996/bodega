// A quién se le fía en «Cobrar»: la lista quieta, quién está elegido y la hoja de buscar (spec 010,
// plan.md, «Pantallas»; contrato/valores.md, «Orden y búsqueda»).
import { useFocusEffect, useRouter } from 'expo-router';
import { useCallback, useMemo, useRef, useState } from 'react';

import { conElMismoNombre, paraCobrar } from '../clientes/clientes';
import { type ClienteQueSeVe, useClientes } from '../clientes/useClientes';
import { dejar, tomar } from '../productos/recados';
import { useReposo } from './ConHoja';

/** `caben`: cuántas personas se ven en la pantalla, sin buscar. */
export function useAQuien(caben: number) {
  const router = useRouter();
  const { clientes, estado, de } = useClientes();
  const [elegidoId, setElegidoId] = useState<string | null>(null);
  /** Se eligió sin que se viera en la lista: va primero. */
  const [primero, setPrimero] = useState<string | null>(null);
  const [buscando, setBuscando] = useState(false);
  const { reposa, reposar } = useReposo();

  // El orden es el de la primera vez que se ve la lista: una bajada no la mueve bajo el dedo. Quien
  // llega después va al final.
  const [orden, setOrden] = useState<string[]>([]);
  const puestos = useMemo(() => new Set(orden), [orden]);
  const nuevos = estado === 'cargando' ? [] : clientes.filter(({ id }) => !puestos.has(id));
  if (nuevos.length > 0) setOrden([...orden, ...paraCobrar(nuevos).map(({ id }) => id)]);

  const ordenados = useMemo(
    () => orden.map(de).filter((cliente): cliente is ClienteQueSeVe => cliente !== undefined),
    [orden, de],
  );
  const repetidos = useMemo(() => conElMismoNombre(clientes), [clientes]);
  // Si deja de estar en la lista, nadie queda elegido.
  const elegido = elegidoId === null ? undefined : de(elegidoId);

  const delante = primero === null ? undefined : de(primero);
  const aLaVista = (
    delante ? [delante, ...ordenados.filter((cliente) => cliente !== delante)] : ordenados
  ).slice(0, caben);
  // Al elegido siempre se le ve, aunque quepan menos que cuando se le eligió.
  if (elegido && !aLaVista.includes(elegido)) aLaVista.splice(caben - 1, 1, elegido);

  const cerrarHoja = useCallback(() => {
    reposar();
    setBuscando(false);
  }, [reposar]);

  function elegir(id: string) {
    if (!aLaVista.some((cliente) => cliente.id === id)) setPrimero(id);
    setElegidoId(id);
  }

  // Lo que deja «Cliente nuevo» vale solo si se fue desde aquí: nadie viene elegido de otro lado.
  const fue = useRef(false);
  const alVolver = useRef(elegir);
  alVolver.current = elegir;
  useFocusEffect(
    useCallback(() => {
      const id = tomar('elegido');
      if (id && fue.current) alVolver.current(id);
      fue.current = false;
    }, []),
  );

  return {
    estado,
    aLaVista,
    /** Todos, en el orden en que se muestran. */
    ordenados,
    hayMas: ordenados.length > aLaVista.length,
    repetidos,
    elegido,
    elegir,
    buscando,
    /** Recién se cerró la hoja: el segundo toque no debe caer en lo de atrás. */
    reposa,
    buscar: () => setBuscando(true),
    cerrarHoja,
    /** Abre «Cliente nuevo». El recado va siempre, aunque vacío: así sabe que vino de aquí. */
    agregar: (nombre = '') => {
      if (fue.current) return;
      fue.current = true;
      if (buscando) cerrarHoja();
      dejar('nombreEscrito', nombre);
      router.navigate('/cliente/nuevo');
    },
  };
}
