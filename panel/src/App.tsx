import { useState } from 'react';

import { Bodega } from './Bodega';
import { Bodegas, type Busqueda } from './Bodegas';
import { useBodegaAbierta } from './historial';
import { Ingreso } from './Ingreso';
import { useSesion } from './sesion';

export function App() {
  const sesion = useSesion();
  if (sesion.estado === 'fuera') return <Ingreso aviso={sesion.aviso} />;
  return <Dentro anterior={sesion.anterior} />;
}

/** Vive lo que dura la sesión: al salir se olvida también lo buscado. */
function Dentro({ anterior }: { anterior?: number | null }) {
  const abierta = useBodegaAbierta();
  const [busqueda, setBusqueda] = useState<Busqueda>({
    filtro: 'por_vencer',
    escrito: '',
  });

  if (abierta !== null) return <Bodega key={abierta} id={abierta} />;
  return <Bodegas anterior={anterior} busqueda={busqueda} alCambiar={setBusqueda} />;
}
