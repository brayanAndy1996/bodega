// 52 «¿Anular esta compra?» (spec 023). Repetir tras quedar sin respuesta no resta dos veces.
import type { Compra } from '@mi-bodega/cliente';
import { useRef, useState } from 'react';

import { useSoloVer } from '../plan/NoSeAnota';
import { nombreDelDia } from '../ventas/textos';
import { anular } from './gastos';
import { Pregunta } from './Pregunta';
import {
  ANULANDO,
  anulada,
  cantidadDe,
  pagadoDe,
  PREGUNTA_ANULAR,
  QUE_PASA_AL_ANULAR,
  SI_ANULAR,
  SIN_RESPUESTA_AL_ANULAR,
} from './textos';

export function PreguntaAnular({
  compra,
  hoy,
  sinInternet,
  abajo,
  alNo,
  alAnular,
  alCambiada,
  alSoloDueno,
}: {
  compra: Compra;
  hoy: string;
  sinInternet: boolean;
  abajo: number;
  /** `duda`: se pidió anular y no se sabe si se anuló. */
  alNo: (duda: boolean) => void;
  alAnular: (texto: string) => void;
  /** La compra ya no es la que se veía. */
  alCambiada: (mensaje: string) => void;
  alSoloDueno: (mensaje: string) => void;
}) {
  const [anulando, setAnulando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const soloVer = useSoloVer();
  const ocupado = useRef(false);
  const duda = useRef(false);

  async function enviar() {
    if (ocupado.current || sinInternet || soloVer) return;
    ocupado.current = true;
    setAnulando(true);
    setFallo(null);
    const resultado = await anular(compra.id);
    ocupado.current = false;
    setAnulando(false);
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'listo') return alAnular(anulada(resultado.datos));
    if (resultado.estado === 'sin_conexion') {
      duda.current = true;
      return setFallo(SIN_RESPUESTA_AL_ANULAR);
    }
    const { codigo, mensaje } = resultado;
    if (codigo === 'solo_dueno') return alSoloDueno(mensaje);
    if (codigo === 'compra_no_existe') return alCambiada(mensaje);
    // Un 503 no dice si se anuló.
    if (codigo === 'no_disponible') duda.current = true;
    setFallo(mensaje);
  }

  return (
    <Pregunta
      titulo={PREGUNTA_ANULAR}
      que={`${compra.nombre} · ${cantidadDe(compra)}`}
      monto={compra.pagado == null ? null : pagadoDe(compra)}
      cuando={nombreDelDia(compra.dia, hoy)}
      explica={QUE_PASA_AL_ANULAR}
      si={SI_ANULAR}
      haciendo={ANULANDO}
      enviando={anulando}
      fallo={fallo}
      sinInternet={sinInternet}
      abajo={abajo}
      alSi={() => void enviar()}
      alNo={() => {
        if (!ocupado.current) alNo(duda.current);
      }}
    />
  );
}
