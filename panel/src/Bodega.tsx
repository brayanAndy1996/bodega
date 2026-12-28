// Pantallas 41, y desde ella la 42.
import { verBodega, type Activacion, type BodegaConPagos } from '@mi-bodega/cliente/panel';
import { useEffect, useRef, useState } from 'react';

import { Activar } from './Activar';
import { Deshacer, type Pregunta } from './Deshacer';
import { escribirDia } from './fechas';
import { volverALaLista } from './historial';
import {
  Cargando,
  celularYPlan,
  enfocar,
  Estado,
  Icono,
  NoSePudo,
  PLANES,
  Principal,
} from './piezas';
import { conSesion, type Fallo } from './sesion';
import { escribirSoles } from './soles';

/** `vuelta`: cuántas veces se pidió. Lo de una vuelta anterior no se muestra. */
type Carga = { vuelta: number } & ({ datos: BodegaConPagos } | { fallo: Fallo });

type Aviso = { tono: 'bien' | 'ojo' | 'mal'; texto: string };

export function Bodega({ id }: { id: string }) {
  const [vuelta, setVuelta] = useState(0);
  /** La última pedida: una respuesta que llega tarde no puede quedarse con la de antes. */
  const pedida = useRef(0);
  const [carga, setCarga] = useState<Carga | null>(null);
  const [aviso, setAviso] = useState<Aviso | null>(null);
  const [activando, setActivando] = useState(false);
  const [pregunta, setPregunta] = useState<Pregunta | null>(null);

  const anunciado = useRef<HTMLParagraphElement>(null);

  // Tras activar o deshacer, lo que se tocó ya no está: el teclado queda en el aviso. Va en un efecto,
  // que corre después de que la ficha enfoque su título y de que la hoja devuelva el foco.
  useEffect(() => anunciado.current?.focus(), [aviso]);

  useEffect(() => {
    let vigente = true;
    void conSesion((url, token) => verBodega(url, token, id)).then((r) => {
      if (!vigente || !r) return;
      setCarga(r.estado === 'listo' ? { vuelta, datos: r.datos } : { vuelta, fallo: r });
    });
    return () => {
      vigente = false;
    };
  }, [id, vuelta]);

  const actual = carga?.vuelta === vuelta ? carga : null;
  const datos = actual && 'datos' in actual ? actual.datos : null;
  const poner = (nuevos: BodegaConPagos) => setCarga({ vuelta: pedida.current, datos: nuevos });
  const recargar = () => setVuelta((pedida.current += 1));
  /** La bodega cambió mientras se miraba: se dice, y se trae la de ahora. */
  const cambio = (mensaje: string) => {
    setAviso({ tono: 'mal', texto: mensaje });
    recargar();
  };
  const enFormulario = activando && datos !== null;

  // El aviso no cambia de sitio entre la bodega y el formulario: así el lector de pantalla lo dice.
  return (
    <main className="pagina">
      {!enFormulario && (
        <div>
          <button type="button" className="boton claro" onClick={volverALaLista}>
            <Icono nombre="back" />
            Volver
          </button>
        </div>
      )}
      <div className="anuncio" role="status">
        {aviso && aviso.tono !== 'mal' && (
          <p ref={anunciado} tabIndex={-1} className={`aviso ${aviso.tono}`}>
            {aviso.texto}
          </p>
        )}
      </div>
      {aviso?.tono === 'mal' && (
        <p className="aviso mal" role="alert">
          {aviso.texto}
        </p>
      )}
      {!actual && <Cargando />}
      {actual && 'fallo' in actual && <NoSePudo fallo={actual.fallo} alProbar={recargar} />}
      {datos && activando && (
        <Activar
          datos={datos}
          alGuardar={(nuevos, deshecha) => {
            poner(nuevos);
            setActivando(false);
            setAviso(
              deshecha
                ? {
                    tono: 'ojo',
                    texto: 'Ese pago ya se deshizo. Mira cómo quedó la bodega.',
                  }
                : {
                    tono: 'bien',
                    texto: `Listo. Pagado hasta el ${escribirDia(nuevos.bodega.ultimo_dia)}.`,
                  },
            );
          }}
          alCambiar={(mensaje) => {
            setActivando(false);
            cambio(mensaje);
          }}
          alCancelar={(enDuda) => {
            setActivando(false);
            if (enDuda) recargar();
          }}
        />
      )}
      {datos && !activando && (
        <Ficha
          datos={datos}
          avisado={aviso !== null && aviso.tono !== 'mal'}
          alActivar={() => {
            setAviso(null);
            setActivando(true);
          }}
          alDeshacer={(nueva) => {
            setAviso(null);
            setPregunta(nueva);
          }}
        />
      )}
      {datos && pregunta && (
        <Deshacer
          bodegaId={id}
          pregunta={pregunta}
          alDeshecho={(nuevos) => {
            setPregunta(null);
            poner(nuevos);
            setAviso({ tono: 'bien', texto: 'Listo. Ese pago ya no cuenta.' });
          }}
          alCambiar={(mensaje) => {
            setPregunta(null);
            cambio(mensaje);
          }}
          alCerrar={(enDuda) => {
            setPregunta(null);
            if (enDuda) recargar();
          }}
        />
      )}
    </main>
  );
}

function Ficha({
  datos: { bodega, si_activas, activaciones, deshacer },
  avisado,
  alActivar,
  alDeshacer,
}: {
  datos: BodegaConPagos;
  /** El teclado va al aviso, no al título. */
  avisado: boolean;
  alActivar: () => void;
  alDeshacer: (pregunta: Pregunta) => void;
}) {
  // Se decide al aparecer: quitar el aviso después no mueve el teclado.
  const [conTitulo] = useState(!avisado);
  return (
    <>
      <section className="tarjeta ficha">
        <h1 ref={conTitulo ? enfocar : undefined} tabIndex={-1} className="nombre">
          {bodega.nombre}
        </h1>
        <span className="suave">{celularYPlan(bodega)}</span>
        <Estado bodega={bodega} />
        <span className="nota">Registrada el {escribirDia(bodega.registrada)}</span>
      </section>
      {si_activas.length > 0 ? (
        <Principal onClick={alActivar}>Activar o ampliar</Principal>
      ) : (
        <p className="aviso bien">
          Ya está pagada hasta el {escribirDia(bodega.ultimo_dia)}. Por ahora no se puede ampliar
          más.
        </p>
      )}
      <h2>Pagos anotados</h2>
      {activaciones.length === 0 ? (
        <p className="suave">Todavía no hay pagos.</p>
      ) : (
        <ul className="lista pagos">
          {activaciones.map((pago) => (
            <Pago
              key={pago.id}
              pago={pago}
              alDeshacer={
                deshacer?.activacion_id === pago.id
                  ? () =>
                      alDeshacer({
                        ...deshacer,
                        seCierra: bodega.plan === 'negocio' && deshacer.plan === 'basico',
                      })
                  : undefined
              }
            />
          ))}
        </ul>
      )}
    </>
  );
}

function Pago({ pago, alDeshacer }: { pago: Activacion; alDeshacer?: () => void }) {
  const meses = pago.meses === 1 ? '1 mes' : `${pago.meses} meses`;
  const monto = pago.monto === 0 ? 'Sin cobro' : escribirSoles(pago.monto);
  return (
    <li className={`tarjeta pago${pago.deshecha ? ' deshecho' : ''}`}>
      <span className="que">
        <strong>
          {meses} · {PLANES[pago.plan]} · {monto}
        </strong>
        {pago.deshecha && <span className="etiqueta">Deshecho</span>}
      </span>
      <span className="nota">
        Anotado el {escribirDia(pago.dia)}. Usuario: {pago.administrador}
      </span>
      {alDeshacer && (
        <button type="button" className="boton peligro" onClick={alDeshacer}>
          Deshacer
        </button>
      )}
    </li>
  );
}
