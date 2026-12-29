// Pantallas 45. El código vive solo en el estado de esta: al salir de ella se olvida.
import { crearCodigoDePin, type BodegaDelPanel, type CodigoDePin } from '@mi-bodega/cliente/panel';
import { useRef, useState } from 'react';

import { escribirDia, escribirMomento } from './fechas';
import { AvisoMal, enfocar, escribirCelular, Icono, Marcar, Principal } from './piezas';
import { conSesion } from './sesion';

const EN_DUDA = 'No sabemos si se creó. Toca «Crear código» otra vez: el de antes dejará de servir.';

/** «1234 5678 9012», con espacios comunes: así se puede copiar a mano. */
const escribirCodigo = (codigo: string) => codigo.replace(/\d{4}(?=\d)/g, '$& ');

/** El que se pega en su chat. La app saca de aquí las 12 cifras. */
const armarMensaje = ({ codigo, vence }: CodigoDePin) =>
  [
    'Hola. Este es tu código para crear un PIN nuevo en Mi Bodega:',
    escribirCodigo(codigo),
    `Vence el ${escribirMomento(vence)} y sirve una vez.`,
    'En la app toca «¿Olvidaste tu PIN?» y luego «Ya tengo mi código».',
    'No se lo des a nadie. Si no lo pediste, no hagas nada: tu PIN sigue igual.',
  ].join('\n');

const conFoco = (elemento: HTMLElement | null) => elemento?.focus();

export function OlvidoPin({
  bodega,
  alCambiar,
  alSalir,
}: {
  bodega: BodegaDelPanel;
  /** Un 409: la bodega ya no es la que se miraba. */
  alCambiar: (mensaje: string) => void;
  alSalir: () => void;
}) {
  const [comprobado, setComprobado] = useState(false);
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState<{ mensaje: string; espera?: number } | null>(null);
  const [creado, setCreado] = useState<CodigoDePin | null>(null);
  const enCurso = useRef(false);

  const celular = bodega.celular ?? '';
  // Con espacios que no parten el número.
  const numero = escribirCelular(celular).replaceAll(' ', '\u00a0');

  async function crear() {
    if (enCurso.current) return;
    enCurso.current = true;
    setEnviando(true);
    setFallo(null);
    // Si al llegar ya no está esta pantalla, React no dibuja nada: el código se pierde aquí.
    const r = await conSesion((url, token) => crearCodigoDePin(url, token, bodega.id));
    enCurso.current = false;
    if (!r) return;
    setEnviando(false);
    if (r.estado === 'listo') return setCreado(r.datos);
    // Un 503 puede llegar cuando la base se cayó al guardar.
    if (r.estado === 'sin_conexion' || r.codigo === 'no_disponible') {
      return setFallo({ mensaje: EN_DUDA });
    }
    if (r.codigo === 'bodega_sin_dueno') return alCambiar(r.mensaje);
    const espera = r.esperaSegundos;
    setFallo({ mensaje: r.mensaje, ...(espera ? { espera: espera * 1000 } : {}) });
  }

  return (
    <div className={`olvido${creado ? ' creado' : ''}`}>
      <header>
        <h1 ref={enfocar} tabIndex={-1}>
          Olvidó su PIN
        </h1>
        {!creado && (
          <>
            <strong>{bodega.nombre}</strong>
            <span className="nota">
              {numero} · Registrada el {escribirDia(bodega.registrada)}
            </span>
          </>
        )}
      </header>
      {/* Está desde antes de que llegue el código: así el lector de pantalla lo dice. */}
      <div className="anuncio" role="status">
        {creado && (
          <section ref={conFoco} tabIndex={-1} className="codigo">
            <span>Código para {numero}</span>
            <strong>{escribirCodigo(creado.codigo)}</strong>
            <span className="nota">Vence el {escribirMomento(creado.vence)}. Sirve una vez.</span>
          </section>
        )}
      </div>
      {creado ? (
        <Entregar mensaje={armarMensaje(creado)} celular={celular} alSalir={alSalir} />
      ) : (
        <>
          <section className="tarjeta comprobar">
            <strong>Antes de crear el código, comprueba que es el dueño:</strong>
            <ul>
              <li>
                Te escribió por WhatsApp desde {numero}. Si fue desde otro número, no sigas.
              </li>
              <li>Te dijo el nombre de su bodega y más o menos cuándo la registró.</li>
            </ul>
          </section>
          <Marcar
            checked={comprobado}
            disabled={enviando}
            onChange={(e) => setComprobado(e.target.checked)}
          >
            Ya comprobé las dos cosas
          </Marcar>
          <div className="notas">
            <p>
              Su PIN y sus celulares siguen igual hasta que use el código. Si le creas otro, el
              anterior deja de servir.
            </p>
            <p className="suave">
              ¿Dice que no creó esta bodega? No le des un código: vería datos de otra persona. Usa
              «Liberar número».
            </p>
          </div>
          <div className="botones">
            {fallo && <AvisoMal {...fallo} />}
            <Principal disabled={enviando || !comprobado} onClick={() => void crear()}>
              {enviando ? 'Creando…' : 'Crear código'}
            </Principal>
            <button type="button" className="boton claro ancho" disabled={enviando} onClick={alSalir}>
              Cancelar
            </button>
          </div>
        </>
      )}
    </div>
  );
}

function Entregar({
  mensaje,
  celular,
  alSalir,
}: {
  mensaje: string;
  celular: string;
  alSalir: () => void;
}) {
  const [copia, setCopia] = useState<'copiado' | 'no_se_pudo' | null>(null);

  async function copiar() {
    try {
      // Sin portapapeles también cae abajo.
      await navigator.clipboard.writeText(mensaje);
      setCopia('copiado');
    } catch {
      setCopia('no_se_pudo');
    }
  }

  return (
    <>
      <p className="mensaje">{mensaje}</p>
      <div className="entregar">
        <button type="button" className="boton principal centrado" onClick={() => void copiar()}>
          {copia === 'copiado' ? 'Copiado' : 'Copiar mensaje'}
        </button>
        <span className="solo-lector" role="status">
          {copia === 'copiado' && 'Copiado'}
        </span>
        {copia === 'no_se_pudo' && (
          <p className="aviso mal" role="alert">
            Cópialo a mano, del recuadro.
          </p>
        )}
        {/* Sin texto: un enlace con el código quedaría en el historial del navegador. */}
        <a
          className="boton claro ancho alto"
          href={`https://wa.me/51${celular}`}
          target="_blank"
          rel="noopener noreferrer"
        >
          <Icono nombre="chat" />
          Abrir su WhatsApp
        </a>
        <p className="nota">
          Pega el mensaje en ese chat y en ningún otro. Al salir de aquí no se vuelve a mostrar.
        </p>
        <button type="button" className="boton claro ancho alto" onClick={alSalir}>
          Listo
        </button>
      </div>
    </>
  );
}
