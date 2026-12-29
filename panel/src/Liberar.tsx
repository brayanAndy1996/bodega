// La pregunta de la pantalla 46.
import { liberarNumero, type BodegaConPagos } from '@mi-bodega/cliente/panel';
import { useRef, useState } from 'react';

import { Hoja } from './Hoja';
import { AvisoMal, escribirCelular, Marcar } from './piezas';
import { conSesion } from './sesion';

const EN_DUDA = 'No sabemos si se liberó. Toca «Sí, liberar» otra vez.';

export function Liberar({
  bodegaId,
  celular,
  alLiberado,
  alCambiar,
  alCerrar,
}: {
  bodegaId: string;
  celular: string;
  alLiberado: (datos: BodegaConPagos) => void;
  /** No se liberó, y la bodega quizá ya no es la que se miraba. */
  alCambiar: (mensaje: string) => void;
  /** `enDuda`: no se sabe si se liberó. */
  alCerrar: (enDuda: boolean) => void;
}) {
  const [escribieron, setEscribieron] = useState(false);
  const [enviando, setEnviando] = useState(false);
  const [enDuda, setEnDuda] = useState(false);
  /** El 429: hoy ya no se puede liberar otro. */
  const [tope, setTope] = useState<{ mensaje: string; espera?: number } | null>(null);
  const enCurso = useRef(false);
  const hoja = useRef<HTMLDialogElement>(null);
  // Con espacios que no parten el número.
  const numero = escribirCelular(celular).replaceAll(' ', '\u00a0');

  async function liberar() {
    if (enCurso.current) return;
    enCurso.current = true;
    setEnviando(true);
    setEnDuda(false);
    setTope(null);
    const r = await conSesion((url, token) => liberarNumero(url, token, bodegaId));
    enCurso.current = false;
    // Con la hoja ya cerrada, lo que llega tarde no cambia lo que se ve.
    if (!r || !hoja.current?.open) return;
    setEnviando(false);
    if (r.estado === 'listo') return alLiberado(r.datos);
    // Un 503 puede llegar cuando la base se cayó al guardar.
    if (r.estado === 'sin_conexion' || r.codigo === 'no_disponible') return setEnDuda(true);
    if (r.codigo === 'demasiados_codigos') {
      const espera = r.esperaSegundos;
      return setTope({ mensaje: r.mensaje, ...(espera ? { espera: espera * 1000 } : {}) });
    }
    alCambiar(r.mensaje);
  }

  return (
    <Hoja
      ref={hoja}
      titulo={`¿Liberar ${numero}?`}
      enviando={enviando}
      enDuda={enDuda}
      alCerrar={alCerrar}
    >
      <div id="que-pasa">
        <p>
          Hazlo solo si te escribieron desde ese número y dicen que no crearon esta bodega. Quien la
          usa ya no podrá entrar. Sus datos se guardan, pero nadie los verá. No se puede deshacer.
        </p>
      </div>
      <Marcar
        checked={escribieron}
        disabled={enviando}
        onChange={(e) => setEscribieron(e.target.checked)}
      >
        Me escribieron desde {numero}
      </Marcar>
      {enDuda && (
        <p className="aviso mal" role="alert">
          {EN_DUDA}
        </p>
      )}
      {tope && <AvisoMal {...tope} />}
      <button
        type="button"
        className="boton peligro grande"
        disabled={enviando || !escribieron}
        onClick={() => void liberar()}
      >
        {enviando ? 'Guardando…' : 'Sí, liberar'}
      </button>
    </Hoja>
  );
}
