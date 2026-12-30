// 37 «¿Quitar este gasto?» (spec 016). «No» queda donde estaba «Anotar gasto»: ahí nunca hay una fila,
// así que dos toques en el mismo punto no quitan.
import type { Gasto } from '@mi-bodega/cliente';
import { useRef, useState } from 'react';

import { useSoloVer } from '../plan/NoSeAnota';
import { nombreDelDia } from '../ventas/textos';
import { quitar } from './gastos';
import { Pregunta } from './Pregunta';
import {
  DEJA_DE_SUMAR,
  PREGUNTA,
  QUITANDO,
  SI_QUITAR,
  SIN_RESPUESTA_AL_QUITAR,
  soles,
} from './textos';

export function PreguntaQuitar({
  gasto,
  hoy,
  sinInternet,
  abajo,
  alNo,
  alQuitar,
  alNoExiste,
  alSoloDueno,
}: {
  gasto: Gasto;
  hoy: string;
  sinInternet: boolean;
  /** El aire de abajo del botón fijo de la pantalla: «No» cae en su lugar. */
  abajo: number;
  /** `duda`: se pidió quitarlo y no se sabe si se quitó. */
  alNo: (duda: boolean) => void;
  alQuitar: () => void;
  alNoExiste: (mensaje: string) => void;
  alSoloDueno: (mensaje: string) => void;
}) {
  const [quitando, setQuitando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const soloVer = useSoloVer();
  const ocupado = useRef(false);
  const duda = useRef(false);

  async function enviar() {
    if (ocupado.current || sinInternet || soloVer) return;
    ocupado.current = true;
    setQuitando(true);
    setFallo(null);
    const resultado = await quitar(gasto.id);
    ocupado.current = false;
    setQuitando(false);
    if (resultado.estado === 'cerrada') return;
    if (resultado.estado === 'listo') return alQuitar();
    if (resultado.estado === 'sin_conexion') {
      duda.current = true;
      return setFallo(SIN_RESPUESTA_AL_QUITAR);
    }
    const { codigo, mensaje } = resultado;
    if (codigo === 'solo_dueno') return alSoloDueno(mensaje);
    if (codigo === 'gasto_no_existe') return alNoExiste(mensaje);
    if (codigo === 'no_disponible') duda.current = true;
    setFallo(mensaje);
  }

  const no = () => {
    if (!ocupado.current) alNo(duda.current);
  };
  return (
    <Pregunta
      titulo={PREGUNTA}
      que={gasto.concepto}
      monto={soles(gasto.monto)}
      cuando={nombreDelDia(gasto.fecha, hoy)}
      explica={DEJA_DE_SUMAR}
      si={SI_QUITAR}
      haciendo={QUITANDO}
      enviando={quitando}
      fallo={fallo}
      sinInternet={sinInternet}
      abajo={abajo}
      alSi={() => void enviar()}
      alNo={no}
    />
  );
}
