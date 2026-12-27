// Lo que «Ingreso» (20c) y la bienvenida (01c) dicen de las ventas de un celular sin sesión, de arriba
// abajo (spec 014; contrato/valores.md, «Ingreso y bienvenida, con ventas en el celular»).
import { useFocusEffect } from 'expo-router';
import { useCallback, useSyncExternalStore } from 'react';

import { Aviso } from '../acceso/Aviso';
import { abrirEntrega, type Entrega } from './entrega';
import { NotaDeNoAceptadas, sinAnotar, yaEstabanSolas } from './SinSenal';
import { TarjetaEntrega } from './TarjetaEntrega';
import { ILEGIBLE } from './textos';
import { useEntrega } from './useEntrega';
import { sesionDeVentas, suscribirVentas, type Ventas, verVentas } from './ventas';

type QueDecir = { entrega: Entrega | null; ventas: Ventas };

/** Al mostrar la pantalla empieza a enviarlas, si se puede. `null`: no hay nada que decir. */
export function useVentasDelCelular(entregar = true): QueDecir | null {
  useFocusEffect(
    useCallback(() => {
      if (entregar) void abrirEntrega();
    }, [entregar]),
  );
  const entrega = useEntrega();
  const ventas = useSyncExternalStore(suscribirVentas, verVentas);
  // Con una sesión lo dice «Inicio».
  const conSesion = useSyncExternalStore(suscribirVentas, sesionDeVentas) !== null;
  const hayNota = sinAnotar(ventas.noAceptadas).length > 0 || yaEstabanSolas(ventas).length > 0;
  return !conSesion && (entrega || hayNota || ventas.ilegible) ? { entrega, ventas } : null;
}

export function VentasDelCelular({ entrega, ventas }: QueDecir) {
  return (
    <>
      {entrega ? <TarjetaEntrega entrega={entrega} /> : null}
      <NotaDeNoAceptadas porEnviar={ventas.porEnviar} noAceptadas={ventas.noAceptadas} />
      {ventas.ilegible ? <Aviso texto={ILEGIBLE} /> : null}
    </>
  );
}
