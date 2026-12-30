// Pantallas 42.
import type { BodegaConPagos, Plan } from '@mi-bodega/cliente/panel';
import { useState, type FormEvent } from 'react';

import { crearActivacion } from './activacion';
import { escribirDia } from './fechas';
import { celularYPlan, enfocar, Estado, PLANES, Principal } from './piezas';
import { leerMonto } from './soles';

const EN_DUDA = 'No sabemos si se guardó. Toca «Probar de nuevo»: no se anotará dos veces.';
const CELULARES: Record<Plan, string> = {
  basico: 'un celular',
  negocio: 'hasta 5 celulares',
};
const MESES = Array.from({ length: 12 }, (_, i) => i + 1);

export function Activar({
  datos: { bodega, si_activas },
  alGuardar,
  alCambiar,
  alCancelar,
}: {
  datos: BodegaConPagos;
  alGuardar: (datos: BodegaConPagos, deshecha: boolean) => void;
  /** Un 409: la bodega ya no es la que se miraba. */
  alCambiar: (mensaje: string) => void;
  /** `enDuda`: no se sabe si se guardó. */
  alCancelar: (enDuda: boolean) => void;
}) {
  const [activacion] = useState(() => crearActivacion(bodega.id));
  const [plan, setPlan] = useState<Plan | null>(null);
  const [meses, setMeses] = useState<number | null>(null);
  const [escrito, setEscrito] = useState('');
  const [salio, setSalio] = useState(false);
  const [enviando, setEnviando] = useState(false);
  /** Queda así hasta que se sepa: mientras tanto nada se cambia. */
  const [enDuda, setEnDuda] = useState(false);
  const [rechazo, setRechazo] = useState<string | null>(null);

  const monto = leerMonto(escrito);
  const hasta = meses === null ? undefined : si_activas[meses - 1];
  const pedido =
    plan && meses && hasta && monto !== null ? { plan, meses, monto, ultimo_dia: hasta } : null;
  const malEscrito = salio && monto === null;
  const quieto = enviando || enDuda;

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    if (!pedido || enviando) return;
    setEnviando(true);
    setRechazo(null);
    const r = await activacion.enviar(pedido);
    if (r.estado === 'fuera') return;
    setEnviando(false);
    setEnDuda(r.estado === 'en_duda');
    if (r.estado === 'guardada') alGuardar(r.datos, r.deshecha);
    else if (r.estado === 'cambiada') alCambiar(r.mensaje);
    else if (r.estado === 'rechazada') setRechazo(r.mensaje);
  }

  return (
    <form className="activar" autoComplete="off" onSubmit={(evento) => void enviar(evento)}>
      <header className="quien">
        <h1 ref={enfocar} tabIndex={-1} className="nombre">
          {bodega.nombre}
        </h1>
        <span className="nota">{celularYPlan(bodega)}</span>
        <Estado bodega={bodega} />
      </header>

      <fieldset className="preguntas" disabled={quieto} onChange={() => setRechazo(null)}>
        <fieldset className="planes">
          <legend>¿Qué plan?</legend>
          {(['basico', 'negocio'] as const).map((cual) => (
            <label key={cual} className="plan">
              <input
                type="radio"
                name="plan"
                checked={plan === cual}
                onChange={() => setPlan(cual)}
              />
              <span>
                <strong>{PLANES[cual]}:</strong> {CELULARES[cual]}
              </span>
            </label>
          ))}
        </fieldset>
        <fieldset>
          <legend>¿Cuántos meses?</legend>
          <div className="meses">
            {MESES.map((cuantos) => (
              <label key={cuantos} className="mes">
                <input
                  type="radio"
                  name="meses"
                  checked={meses === cuantos}
                  // Los que pasan del tope no tienen fecha.
                  disabled={cuantos > si_activas.length}
                  onChange={() => setMeses(cuantos)}
                />
                <span>{cuantos}</span>
              </label>
            ))}
          </div>
        </fieldset>
        <div className="monto">
          <label htmlFor="monto">¿Cuánto te pagó?</label>
          <div className="casilla">
            <span aria-hidden="true">S/</span>
            <input
              id="monto"
              type="text"
              inputMode="decimal"
              aria-invalid={malEscrito}
              aria-describedby={malEscrito ? 'monto-mal monto-nota' : 'monto-nota'}
              value={escrito}
              onChange={(e) => setEscrito(e.target.value)}
              onBlur={() => setSalio(true)}
            />
          </div>
          <p id="monto-nota" className="nota">
            Si no le cobraste, escribe 0.
          </p>
          {malEscrito && (
            <p id="monto-mal" className="aviso mal" role="alert">
              Escribe cuánto te pagó, por ejemplo 30 o 30.50.
            </p>
          )}
        </div>
      </fieldset>

      <div className="resumen" role="status">
        {pedido && !enDuda && (
          <>
            <p className="aviso bien fuerte">
              Quedará en plan {PLANES[pedido.plan]} hasta el {escribirDia(pedido.ultimo_dia)}.
            </p>
            {bodega.plan === 'negocio' && pedido.plan === 'basico' && (
              <p className="aviso ojo">
                Se cerrará en sus celulares, menos en el último que usó el dueño. Si tiene vendedores, quedarán sin acceso.
              </p>
            )}
          </>
        )}
      </div>
      {(enDuda && !enviando) || rechazo ? (
        <p className="aviso mal" role="alert">
          {rechazo ?? EN_DUDA}
        </p>
      ) : null}

      <div className="botones">
        <Principal type="submit" disabled={enviando || !pedido}>
          {enviando ? 'Guardando…' : enDuda ? 'Probar de nuevo' : 'Sí, activar'}
        </Principal>
        <button
          type="button"
          className="boton claro ancho"
          disabled={enviando}
          // Sin salir de la casilla del monto: su aviso movería el botón justo al tocarlo.
          onMouseDown={(evento) => evento.preventDefault()}
          onClick={() => alCancelar(enDuda)}
        >
          Cancelar
        </button>
      </div>
    </form>
  );
}
