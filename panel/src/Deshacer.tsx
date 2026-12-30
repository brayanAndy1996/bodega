// La pregunta de la pantalla 41.
import { SIN_CONEXION } from '@mi-bodega/cliente';
import { deshacerActivacion, type AlDeshacer, type BodegaConPagos } from '@mi-bodega/cliente/panel';
import { useRef, useState } from 'react';

import { escribirDia } from './fechas';
import { Hoja } from './Hoja';
import { PLANES } from './piezas';
import { conSesion } from './sesion';

/** Lo que se vio al tocar «Deshacer»: se deshace ese pago y no otro. */
export type Pregunta = AlDeshacer & { seCierra: boolean };

export function Deshacer({
  bodegaId,
  pregunta: { activacion_id, plan, ultimo_dia, seCierra },
  alDeshecho,
  alCambiar,
  alCerrar,
}: {
  bodegaId: string;
  pregunta: Pregunta;
  alDeshecho: (datos: BodegaConPagos) => void;
  alCambiar: (mensaje: string) => void;
  /** `enDuda`: no se sabe si se deshizo. */
  alCerrar: (enDuda: boolean) => void;
}) {
  const [enviando, setEnviando] = useState(false);
  const [enDuda, setEnDuda] = useState(false);
  const enCurso = useRef(false);
  const hoja = useRef<HTMLDialogElement>(null);

  async function deshacer() {
    if (enCurso.current) return;
    enCurso.current = true;
    setEnviando(true);
    setEnDuda(false);
    const r = await conSesion((url, token) =>
      deshacerActivacion(url, token, bodegaId, activacion_id),
    );
    enCurso.current = false;
    // Con la hoja ya cerrada, la bodega se pidió otra vez: lo que llega tarde no la tapa.
    if (!r || !hoja.current?.open) return;
    setEnviando(false);
    if (r.estado === 'listo') return alDeshecho(r.datos);
    // Un 503 puede llegar cuando la base se cayó al guardar.
    if (r.estado === 'sin_conexion' || r.codigo === 'no_disponible') return setEnDuda(true);
    alCambiar(r.mensaje);
  }

  return (
    <Hoja
      ref={hoja}
      titulo="¿Deshacer este pago?"
      enviando={enviando}
      enDuda={enDuda}
      alCerrar={alCerrar}
    >
      <div id="que-pasa">
        <p>
          Volverá al plan {PLANES[plan]}, hasta el {escribirDia(ultimo_dia)}. Los celulares que se
          cerraron tienen que entrar otra vez.
        </p>
        {seCierra && <p>Se cerrará en sus celulares, menos en el último que usó el dueño. Si tiene vendedores, quedarán sin acceso.</p>}
      </div>
      {enDuda && (
        <p className="aviso mal" role="alert">
          {SIN_CONEXION}
        </p>
      )}
      <button
        type="button"
        className="boton peligro grande"
        disabled={enviando}
        onClick={() => void deshacer()}
      >
        {enviando ? 'Guardando…' : enDuda ? 'Probar de nuevo' : 'Sí, deshacer'}
      </button>
    </Hoja>
  );
}
